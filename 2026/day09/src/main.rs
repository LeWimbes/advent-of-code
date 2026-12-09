use std::collections::VecDeque;

use aoc_utils::{
    Solution,
    grid::{Direction, Grid, Pos},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Obstruction,
    DamagedTrace,
    VerticalTrace,
    HorizontalTrace,
    BelowRightTrace,
    BelowLeftTrace,
    AboveRightTrace,
    AboveLeftTrace,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Connection {
    Connected,
    Disconnected,
    Unknown,
}

impl Tile {
    const ALL: [Self; 8] = [
        Self::Obstruction,
        Self::DamagedTrace,
        Self::VerticalTrace,
        Self::HorizontalTrace,
        Self::BelowRightTrace,
        Self::BelowLeftTrace,
        Self::AboveRightTrace,
        Self::AboveLeftTrace,
    ];

    fn printing_time(self) -> usize {
        match self {
            Self::Obstruction | Self::DamagedTrace => 0,
            Self::VerticalTrace => 2,
            Self::HorizontalTrace => 3,
            Self::BelowRightTrace => 5,
            Self::BelowLeftTrace => 7,
            Self::AboveRightTrace => 11,
            Self::AboveLeftTrace => 13,
        }
    }

    fn connections(self) -> [Connection; 4] {
        match self {
            Self::Obstruction => [Connection::Disconnected; 4],
            Self::DamagedTrace => [Connection::Unknown; 4],
            Self::VerticalTrace => [
                Connection::Connected,
                Connection::Disconnected,
                Connection::Connected,
                Connection::Disconnected,
            ],
            Self::HorizontalTrace => [
                Connection::Disconnected,
                Connection::Connected,
                Connection::Disconnected,
                Connection::Connected,
            ],
            Self::BelowRightTrace => [
                Connection::Disconnected,
                Connection::Connected,
                Connection::Connected,
                Connection::Disconnected,
            ],
            Self::BelowLeftTrace => [
                Connection::Disconnected,
                Connection::Disconnected,
                Connection::Connected,
                Connection::Connected,
            ],
            Self::AboveRightTrace => [
                Connection::Connected,
                Connection::Connected,
                Connection::Disconnected,
                Connection::Disconnected,
            ],
            Self::AboveLeftTrace => [
                Connection::Connected,
                Connection::Disconnected,
                Connection::Disconnected,
                Connection::Connected,
            ],
        }
    }
}

#[derive(Clone)]
struct Board {
    tiles: Grid<Tile>,
    connection_south: Grid<Connection>,
    connection_east: Grid<Connection>,
    total_traces: usize,
    damaged_traces: usize,
}

impl Board {
    fn parse(input: &str) -> Self {
        let mut obstructions = 0;
        let mut damaged_traces = 0;
        let tiles = Grid::parse(input, |c| match c {
            '#' => {
                obstructions += 1;
                Tile::Obstruction
            }
            '.' => {
                damaged_traces += 1;
                Tile::DamagedTrace
            }
            '|' => Tile::VerticalTrace,
            '-' => Tile::HorizontalTrace,
            'F' => Tile::BelowRightTrace,
            '7' => Tile::BelowLeftTrace,
            'L' => Tile::AboveRightTrace,
            'J' => Tile::AboveLeftTrace,
            _ => panic!("Invalid tile: {c}"),
        });

        let mut board = Self {
            total_traces: tiles.width() * tiles.height() - obstructions,
            damaged_traces,
            connection_south: Grid::new(tiles.width(), tiles.height() - 1, Connection::Unknown),
            connection_east: Grid::new(tiles.width() - 1, tiles.height(), Connection::Unknown),
            tiles,
        };

        // Don't overwrite connections other tiles might add.
        let known: Vec<(Pos, Tile)> = board
            .tiles
            .iter()
            .filter(|(_, tile)| **tile != Tile::DamagedTrace)
            .map(|(pos, tile)| (pos, *tile))
            .collect();
        for (pos, tile) in known {
            board.set_connections(pos, tile.connections());
        }

        board
    }

    fn printing_time(&self) -> usize {
        self.tiles
            .iter()
            .map(|(pos, tile)| {
                let position_factor = 1 + pos.y + 1000 * pos.x;
                tile.printing_time() * position_factor
            })
            .sum()
    }

    fn get_connections(&self, pos: Pos) -> [Connection; 4] {
        let north = if pos.y > 0 {
            self.connection_south[Pos::new(pos.x, pos.y - 1)]
        } else {
            Connection::Disconnected
        };
        let east = if pos.x < self.connection_east.width() {
            self.connection_east[pos]
        } else {
            Connection::Disconnected
        };
        let south = if pos.y < self.connection_south.height() {
            self.connection_south[pos]
        } else {
            Connection::Disconnected
        };
        let west = if pos.x > 0 {
            self.connection_east[Pos::new(pos.x - 1, pos.y)]
        } else {
            Connection::Disconnected
        };
        [north, east, south, west]
    }

    fn set_connections(&mut self, pos: Pos, connections: [Connection; 4]) {
        if pos.y > 0 {
            self.connection_south[Pos::new(pos.x, pos.y - 1)] = connections[0];
        }
        if pos.x < self.connection_east.width() {
            self.connection_east[pos] = connections[1];
        }
        if pos.y < self.connection_south.height() {
            self.connection_south[pos] = connections[2];
        }
        if pos.x > 0 {
            self.connection_east[Pos::new(pos.x - 1, pos.y)] = connections[3];
        }
    }

    /// Adds the traces for any tile that can be restored by looking at its neighbors.
    /// Returns how many traces were restored.
    fn add_simple_connections(&mut self) -> usize {
        let mut restored_traces = 0;

        let mut queue: VecDeque<Pos> = self
            .tiles
            .iter()
            .filter(|(_, t)| **t == Tile::DamagedTrace)
            .map(|(pos, _)| pos)
            .collect();

        while let Some(pos) = queue.pop_front() {
            if self.tiles[pos] != Tile::DamagedTrace {
                continue;
            }
            let connections = self.get_connections(pos);
            let unknown_count = connections
                .iter()
                .filter(|&&c| c == Connection::Unknown)
                .count();
            let connected_count = connections
                .iter()
                .filter(|&&c| c == Connection::Connected)
                .count();
            // Either we can add connections, or we can add disconnections.
            let connection_to_add = if unknown_count + connected_count == 2 {
                Connection::Connected
            } else if connected_count == 2 && unknown_count > 0 {
                Connection::Disconnected
            } else {
                continue;
            };

            let new_connections = connections.map(|c| match c {
                Connection::Unknown => connection_to_add,
                _ => c,
            });
            let new_tile = *Tile::ALL
                .iter()
                .filter(|&&tile| tile != Tile::DamagedTrace)
                .find(|&&tile| tile.connections() == new_connections)
                .unwrap_or_else(|| panic!("No tile found for connections: {new_connections:?}"));

            self.tiles[pos] = new_tile;
            restored_traces += 1;
            self.set_connections(pos, new_connections);

            // Add neighbors to the queue to check if they can be restored now.
            self.tiles
                .neighbors4(pos)
                .filter(|&neighbor_pos| self.tiles[neighbor_pos] == Tile::DamagedTrace)
                .for_each(|neighbor_pos| queue.push_back(neighbor_pos));
        }

        self.damaged_traces -= restored_traces;
        restored_traces
    }

    /// Follows the trace from the open end `start`
    /// (a damaged trace with exactly one connected side)
    /// to the open end at its other side.
    /// Returns that end and the number of tiles in the segment, both ends included.
    fn find_end(&self, start: Pos) -> Option<(Pos, usize)> {
        let mut pos = start;
        let mut came_from: Option<Direction> = None;
        let mut segment_length = 1;

        loop {
            let connections = self.get_connections(pos);
            let dir = Direction::ALL4
                .into_iter()
                .zip(connections)
                .find(|&(dir, c)| c == Connection::Connected && Some(dir) != came_from)
                .map(|(dir, _)| dir)?;

            pos = self.tiles.step(pos, dir)?;
            came_from = Some(dir.opposite());
            segment_length += 1;

            if self.tiles[pos] == Tile::DamagedTrace {
                return Some((pos, segment_length));
            }
        }
    }

    /// Disconnects the two open ends of every segment that lie next to each other,
    /// unless that segment already contains every trace.
    /// Returns how many connections were set to `Connection::Disconnected`.
    fn forbid_early_loops(&mut self) -> usize {
        let mut forbidden = 0;

        let mut queue: VecDeque<Pos> = self
            .tiles
            .iter()
            .filter(|(_, t)| **t == Tile::DamagedTrace)
            .map(|(pos, _)| pos)
            .collect();

        while let Some(start) = queue.pop_front() {
            if self.tiles[start] != Tile::DamagedTrace {
                continue;
            }
            let Some((end, segment_length)) = self.find_end(start) else {
                continue;
            };
            if segment_length == self.total_traces {
                // This is the last segment, so we can connect it.
                // Will be done by the next iteration of add_simple_connections.
                continue;
            }

            // If the two ends lie next to each other, connecting them would close the loop early.
            // Setting the connection to Disconnected will prevent that.
            if let Some(i) = Direction::ALL4
                .into_iter()
                .position(|dir| self.tiles.step(start, dir) == Some(end))
            {
                let mut connections = self.get_connections(start);
                if connections[i] == Connection::Unknown {
                    connections[i] = Connection::Disconnected;
                    self.set_connections(start, connections);
                    forbidden += 1;
                }
            }
        }

        forbidden
    }
}

struct Day09;

impl Solution for Day09 {
    type Input<'a> = Board;
    type Output1 = usize;
    type Output2 = usize;

    fn process(input: &str) -> Self::Input<'_> {
        let mut board = Board::parse(input);
        board.add_simple_connections();
        board
    }

    fn part1(board: &Self::Input<'_>) -> Self::Output1 {
        board.printing_time()
    }

    fn part2(board: &Self::Input<'_>) -> Self::Output2 {
        let mut board = board.clone();

        while board.damaged_traces > 0 {
            let forbidden = board.forbid_early_loops();
            let restored = board.add_simple_connections();
            assert!(
                forbidden + restored > 0,
                "Stuck: {} damaged traces left that can't be deduced",
                board.damaged_traces
            );
        }
        board.printing_time()
    }
}

aoc_utils::run!(2026, 9, Day09);

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    aoc_utils::solution_tests!(2026, 9, Day09, examples = [1, 7]);

    #[rstest]
    fn part1_test1(data1: <Day09 as Solution>::Input<'_>) {
        assert_eq!(290_521, Day09::part1(&data1));
    }

    #[rstest]
    fn part1_test2(data2: <Day09 as Solution>::Input<'_>) {
        assert_eq!(1_853_455, Day09::part1(&data2));
    }

    #[rstest]
    fn part2_test1(data1: <Day09 as Solution>::Input<'_>) {
        assert_eq!(662_985, Day09::part2(&data1));
    }

    #[rstest]
    fn part2_test2(data2: <Day09 as Solution>::Input<'_>) {
        assert_eq!(2_663_193, Day09::part2(&data2));
    }
}
