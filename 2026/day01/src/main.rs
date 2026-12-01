use std::collections::HashMap;

use aoc_utils::Solution;

struct Day01;

impl Solution for Day01 {
    type Input<'a> = Vec<u64>;
    type Output1 = u64;
    type Output2 = u64;

    fn process(input: &str) -> Self::Input<'_> {
        let mut id_occurrences: HashMap<u64, u64> = HashMap::new();
        for line in input.lines().filter(|line| !line.is_empty()) {
            *id_occurrences
                .entry(line.parse::<u64>().unwrap())
                .or_insert(0) += 1;
        }
        let mut sorted_ids: Vec<(&u64, &u64)> = id_occurrences.iter().collect();
        sorted_ids.sort_by(|a, b| b.1.cmp(a.1));
        sorted_ids.iter().map(|(id, _)| **id).collect()
    }

    fn part1(sorted_ids: &Self::Input<'_>) -> Self::Output1 {
        sorted_ids[0] * sorted_ids[1] * sorted_ids[2]
    }

    fn part2(sorted_ids: &Self::Input<'_>) -> Self::Output2 {
        sorted_ids[sorted_ids.len() - 3]
            * sorted_ids[sorted_ids.len() - 2]
            * sorted_ids[sorted_ids.len() - 1]
    }
}

aoc_utils::run!(2026, 1, Day01);

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    aoc_utils::solution_tests!(2026, 1, Day01, examples = [1]);

    #[rstest]
    fn part1_test(data1: <Day01 as Solution>::Input<'_>) {
        assert_eq!(186_276, Day01::part1(&data1));
    }

    #[rstest]
    fn part2_test(data1: <Day01 as Solution>::Input<'_>) {
        assert_eq!(193_050, Day01::part2(&data1));
    }
}
