use aoc_utils::Solution;

/// Let's visualize the mappings (indexing from 0, n is the seed length):
/// Step 0. Starts at n+0, length 1, copies from 0
///  5       -> 0 (diff: 5)
///
/// Step 1. Starts at n+1, length 2, copies from 2, 1
///  6       -> 2 (diff:  4)
///  7       -> 1 (diff:  6)
///
/// Step 2. Starts at n+3, length 3, copies from 4, 3, 2
///  8       -> 4 (diff:  4)
///  9       -> 3 (diff:  6)
/// 10       -> 2 (diff:  8)
///
/// Step 3. Starts at n+6, length 4, copies from 6, 5, 4, 3
/// 11 ->  6 -> 2 (diff:  5)
/// 12 ->  5 -> 0 (diff:  7)
/// 13       -> 4 (diff:  9)
/// 14       -> 3 (diff: 11)
///
/// Step 4. Starts at n+10, length 5, copies from 8, 7, 6, 5, 4
/// 15 ->  8 -> 4 (diff:  7)
/// 16 ->  7 -> 1 (diff:  9)
/// 17 ->  6 -> 2 (diff: 11)
/// 18 ->  5 -> 0 (diff: 13)
/// 19       -> 4 (diff: 15)
///
/// Step 5. Starts at n+15, length 6, copies from 10, 9, 8, 7, 6, 5
/// 20 -> 10 -> 2 (diff: 10)
/// 21 ->  9 -> 3 (diff: 12)
/// 22 ->  8 -> 4 (diff: 14)
/// 23 ->  7 -> 1 (diff: 16)
/// 24 ->  6 -> 2 (diff: 18)
/// 25 ->  5 -> 0 (diff: 20)
///
/// ...
///
///
/// Step k adds k+1 characters.
/// Thus, the starting index of the step k is S(k) = n + 1 + 2 + ... + k = n + k(k+1)/2.
/// Character i is in step k if S(k) <= i < S(k+1), which is equivalent to n + k(k+1)/2 <= i < n + (k+1)(k+2)/2.
/// So k is the largest integer k >= 0 such that k(k+1)/2 <= i - n, i.e. k^2 + k - 2(i-n) <= 0.
/// The positive root of k^2 + k - 2(i-n) = 0 is (sqrt(1 + 8(i-n)) - 1)/2.
/// Rounding it down gives k = (isqrt(1 + 8(i-n)) - 1)/2.
/// The offset within step k is o = i - n - k(k+1)/2.
/// Character i is a copy of character j = 2k - o.
/// Plugging in the formula for o gives j = 2k - i + n + k(k+1)/2
///                                       = (k^2 + 5k + 2n - 2i)/2.
fn get_password(seed: &str, start: usize, length: usize) -> String {
    (start - 1..start - 1 + length)
        .map(|i| {
            let mut j = i;
            while j >= seed.len() {
                let k = ((1 + 8 * j - 8 * seed.len()).isqrt() - 1) / 2;
                j = (k * k + 5 * k + 2 * seed.len() - 2 * j) / 2;
            }
            seed.chars().nth(j).unwrap()
        })
        .collect()
}

struct Day08;

impl Solution for Day08 {
    type Input<'a> = (&'a str, usize, usize);
    type Output1 = String;
    type Output2 = String;

    fn process(input: &str) -> Self::Input<'_> {
        let mut lines = input.lines();
        let seed = &lines.next().unwrap()["Seed: ".len()..];
        let start = lines.next().unwrap()["Password start: ".len()..]
            .parse()
            .unwrap();
        let length = lines.next().unwrap()["Password length: ".len()..]
            .parse()
            .unwrap();
        (seed, start, length)
    }

    fn part1((seed, start, length): &Self::Input<'_>) -> Self::Output1 {
        get_password(seed, *start, *length)
    }

    fn part2((seed, start, length): &Self::Input<'_>) -> Self::Output2 {
        get_password(seed, *start + 100_000_000_000_000, *length)
    }
}

aoc_utils::run!(2026, 8, Day08);

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    aoc_utils::solution_tests!(2026, 8, Day08, examples = [1]);

    #[rstest]
    fn part1_test(data1: <Day08 as Solution>::Input<'_>) {
        assert_eq!("dceacbed", Day08::part1(&data1));
    }

    #[rstest]
    fn part2_test(data1: <Day08 as Solution>::Input<'_>) {
        assert_eq!("edebcaac", Day08::part2(&data1));
    }
}
