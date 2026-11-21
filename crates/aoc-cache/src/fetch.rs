//! Fetching data from the Advent of Code website.

use std::cmp::Reverse;
use std::env;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rusqlite::Connection;

use crate::{CacheError, Result};

/// Minimum time between two requests, across all processes sharing the cache.
const MIN_REQUEST_INTERVAL: Duration = Duration::from_secs(1);

/// Identifies this tool to the Advent of Code servers.
const USER_AGENT: &str = "github.com/LeWimbes/advent-of-code (aoc-cache)";

/// Exclusive access to the website, shared by all processes using the same cache directory.
///
/// Macros run inside separate rustc processes, and rust-analyzer may expand them at the same time as cargo.
/// An in-process rate limiter can't coordinate them,
/// so this uses a lock file that also stores the time of the last request.
/// The lock is released when this is dropped.
pub(crate) struct RequestLock {
    file: File,
}

impl RequestLock {
    /// Block until no other process is accessing the website.
    pub(crate) fn acquire(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(CacheError::Lock)?;
        }
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)
            .map_err(CacheError::Lock)?;
        file.lock().map_err(CacheError::Lock)?;
        Ok(Self { file })
    }

    /// Fetch a page, waiting first if the previous request was too recent.
    pub(crate) fn fetch(&mut self, url: &str) -> Result<String> {
        if let Some(elapsed) = self.time_since_last_request()
            && let Some(remaining) = MIN_REQUEST_INTERVAL.checked_sub(elapsed)
        {
            thread::sleep(remaining);
        }

        let result = fetch_text(url);
        self.record_request()?;
        result
    }

    fn time_since_last_request(&mut self) -> Option<Duration> {
        let mut contents = String::new();
        self.file.seek(SeekFrom::Start(0)).ok()?;
        self.file.read_to_string(&mut contents).ok()?;
        let millis = contents.trim().parse().ok()?;
        let last = UNIX_EPOCH + Duration::from_millis(millis);
        // A timestamp in the future (clock changes) counts as just now.
        Some(SystemTime::now().duration_since(last).unwrap_or_default())
    }

    fn record_request(&mut self) -> Result<()> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        self.file.set_len(0).map_err(CacheError::Lock)?;
        self.file
            .seek(SeekFrom::Start(0))
            .map_err(CacheError::Lock)?;
        write!(self.file, "{now}").map_err(CacheError::Lock)
    }
}

fn get_session() -> Result<String> {
    let mut databases: Vec<_> = firefox_profile_dirs()
        .into_iter()
        .filter_map(|dir| fs::read_dir(dir).ok())
        .flatten()
        .filter_map(|entry| {
            let db_path = entry.ok()?.path().join("cookies.sqlite");
            let modified = db_path.metadata().ok()?.modified().ok()?;
            Some((modified, db_path))
        })
        .collect();
    // With several profiles, the one used most recently is the most likely to be logged in.
    databases.sort_by_key(|(modified, _)| Reverse(*modified));
    databases
        .iter()
        .find_map(|(_, db_path)| read_session(db_path))
        .ok_or(CacheError::SessionNotFound)
}

/// Directories that contain Firefox profiles, one directory per profile.
fn firefox_profile_dirs() -> Vec<PathBuf> {
    let home = env::var_os("HOME").map(PathBuf::from);
    let config_home = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| home.as_ref().map(|home| home.join(".config")));

    let mut dirs = Vec::new();
    if let Some(config_home) = config_home {
        dirs.push(config_home.join("mozilla/firefox"));
    }
    if let Some(home) = home {
        dirs.extend([
            home.join(".mozilla/firefox"),
            home.join(".var/app/org.mozilla.firefox/.mozilla/firefox"),
            home.join(".var/app/org.mozilla.firefox/config/mozilla/firefox"),
            home.join("snap/firefox/common/.mozilla/firefox"),
            home.join("Library/Application Support/Firefox/Profiles"),
        ]);
    }
    if let Some(app_data) = env::var_os("APPDATA") {
        dirs.push(PathBuf::from(app_data).join("Mozilla/Firefox/Profiles"));
    }
    dirs
}

/// Read the Advent of Code session cookie from a Firefox cookie database.
///
/// Firefox keeps the database open and writes recent changes to `cookies.sqlite-wal` first.
/// Reading a copy of both files avoids lock conflicts and still includes those changes.
fn read_session(db_path: &Path) -> Option<String> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let tmp_dir = env::temp_dir().join(format!("aoc-cache-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&tmp_dir).ok()?;

    let session = (|| {
        let copy = tmp_dir.join("cookies.sqlite");
        fs::copy(db_path, &copy).ok()?;
        // The WAL file only exists while Firefox has unsaved changes.
        let _ = fs::copy(
            db_path.with_file_name("cookies.sqlite-wal"),
            tmp_dir.join("cookies.sqlite-wal"),
        );
        Connection::open(&copy)
            .ok()?
            .query_row(
                "SELECT value FROM moz_cookies
                 WHERE name = 'session' AND host IN ('adventofcode.com', '.adventofcode.com')
                 ORDER BY lastAccessed DESC",
                [],
                |row| row.get(0),
            )
            .ok()
    })();

    let _ = fs::remove_dir_all(&tmp_dir);
    session
}

fn fetch_text(url: &str) -> Result<String> {
    let session = get_session()?;
    let mut response = ureq::get(url)
        .header("Cookie", &format!("session={session}"))
        .header("User-Agent", USER_AGENT)
        .call()
        .map_err(|e| CacheError::HttpRequest(e.to_string()))?;

    if response.status() != 200 {
        return Err(CacheError::HttpStatus(response.status().as_u16()));
    }

    response
        .body_mut()
        .read_to_string()
        .map_err(|e| CacheError::HttpBody(e.to_string()))
}
