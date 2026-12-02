use aoc_utils::Solution;
use itertools::Itertools;

/// Returns the distance from color `a` to color `b` in the color wheel, where the distance is defined as the number of steps to go from `a` to `b`, wrapping around the wheel if necessary.
/// The distance is always at least 1, and at most 6:
///
///   | 0 1 2 3 4 5
/// --+------------
/// 0 | 6 5 4 3 2 1
/// 1 | 1 6 5 4 3 2
/// 2 | 2 1 6 5 4 3
/// 3 | 3 2 1 6 5 4
/// 4 | 4 3 2 1 6 5
/// 5 | 5 4 3 2 1 6
///
/// 6 - (a + 6 - b) mod 6
fn dist(a: usize, b: usize) -> usize {
    6 - (a + 6 - b) % 6
}

struct Day02;

impl Solution for Day02 {
    type Input<'a> = Vec<usize>;
    type Output1 = usize;
    type Output2 = usize;

    fn process(input: &str) -> Self::Input<'_> {
        input
            .trim()
            .chars()
            .map(|c| match c {
                'r' => 0,
                'o' => 1,
                'y' => 2,
                'g' => 3,
                'b' => 4,
                'v' => 5,
                _ => panic!("Invalid color: {c}"),
            })
            .collect()
    }

    fn part1(program: &Self::Input<'_>) -> Self::Output1 {
        program
            .iter()
            .tuple_windows()
            // Start with the distance from red (0) to the first color.
            .fold(dist(0, program[0]), |acc, (a, b)| acc + dist(*a, *b))
    }

    fn part2(program: &Self::Input<'_>) -> Self::Output2 {
        // The maximum distance is 6, so the maximum distance for a program of length n is n * 6.
        let max_dist = program.len() * 6;
        // It's always best to put the same colors together to maximize the distance.
        // Every time we switch colors, we loose some distance, so we want to minimize the number of switches.
        // In total we loose 5 distance by switching colors until we use orange (1).
        // If we don't have any orange, we can switch to yellow (2) and loose 4 distance.
        // And so on, until we never have to switch colors and we loose 0 distance.
        // So we just need to figure out what the "lowest" color is in the program (besides red (0)).
        let lowest_color = program.iter().copied().filter(|&c| c != 0).min();
        // Then we can calculate the best distance as max_dist - 6 + lowest_color.
        max_dist - 6 + lowest_color.unwrap_or(0)
    }
}

aoc_utils::run!(2026, 2, Day02);

#[cfg(test)]
mod tests {
    use rstest::{fixture, rstest};

    use super::*;

    #[test]
    fn test_dist() {
        let expected = [
            [6, 5, 4, 3, 2, 1],
            [1, 6, 5, 4, 3, 2],
            [2, 1, 6, 5, 4, 3],
            [3, 2, 1, 6, 5, 4],
            [4, 3, 2, 1, 6, 5],
            [5, 4, 3, 2, 1, 6],
        ];
        for (b, row) in expected.iter().enumerate() {
            for (a, &val) in row.iter().enumerate() {
                assert_eq!(dist(a, b), val, "dist({b}, {a}) = {val}");
            }
        }
    }

    aoc_utils::solution_tests!(2026, 2, Day02, examples = []);

    // The examples appear in text, so they are written out here.
    #[fixture]
    fn data1() -> <Day02 as Solution>::Input<'static> {
        Day02::process("obbvb")
    }

    #[fixture]
    fn data2() -> <Day02 as Solution>::Input<'static> {
        Day02::process("roygbv")
    }

    #[fixture]
    fn data3() -> <Day02 as Solution>::Input<'static> {
        Day02::process("vbgyor")
    }

    #[fixture]
    fn data4() -> <Day02 as Solution>::Input<'static> {
        Day02::process("vvvvvv")
    }
    #[fixture]
    fn data5() -> <Day02 as Solution>::Input<'static> {
        Day02::process("rybryb")
    }

    #[fixture]
    fn data6() -> <Day02 as Solution>::Input<'static> {
        Day02::process("vrvbvg")
    }

    #[fixture]
    fn data7() -> <Day02 as Solution>::Input<'static> {
        Day02::process("groovyyoyo")
    }

    #[fixture]
    fn data8() -> <Day02 as Solution>::Input<'static> {
        Day02::process("roygbvroygbvroygbv")
    }

    #[rstest]
    fn part1_test1(data1: <Day02 as Solution>::Input<'_>) {
        assert_eq!(16, Day02::part1(&data1));
    }

    #[rstest]
    fn part1_test2(data2: <Day02 as Solution>::Input<'_>) {
        assert_eq!(11, Day02::part1(&data2));
    }

    #[rstest]
    fn part1_test3(data3: <Day02 as Solution>::Input<'_>) {
        assert_eq!(30, Day02::part1(&data3));
    }

    #[rstest]
    fn part1_test4(data4: <Day02 as Solution>::Input<'_>) {
        assert_eq!(35, Day02::part1(&data4));
    }

    #[rstest]
    fn part2_test1(data5: <Day02 as Solution>::Input<'_>) {
        assert_eq!(32, Day02::part2(&data5));
    }

    #[rstest]
    fn part2_test2(data6: <Day02 as Solution>::Input<'_>) {
        assert_eq!(33, Day02::part2(&data6));
    }

    #[rstest]
    fn part2_test3(data7: <Day02 as Solution>::Input<'_>) {
        assert_eq!(55, Day02::part2(&data7));
    }

    #[rstest]
    fn part2_test4(data8: <Day02 as Solution>::Input<'_>) {
        assert_eq!(103, Day02::part2(&data8));
    }
}
