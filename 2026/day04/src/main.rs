use aoc_utils::Solution;

fn fits(barcode: &[char], l: usize) -> bool {
    for b in 0..l {
        // Check if the colors in position i % l are in agreement or ?.
        let mut color: Option<char> = None;
        for i in (b..barcode.len()).step_by(l) {
            if barcode[i] == '?' {
                continue;
            }
            if *color.get_or_insert(barcode[i]) != barcode[i] {
                return false;
            }
        }
    }

    true
}

fn instructions_for_barcode(barcode: &[char]) -> usize {
    (1..barcode.len())
        .find(|&l| fits(barcode, l))
        // Worst case: the whole barcode is needed as instructions.
        .unwrap_or(barcode.len())
}

struct Day04;

impl Solution for Day04 {
    type Input<'a> = Vec<Vec<char>>;
    type Output1 = usize;
    type Output2 = usize;

    fn process(input: &str) -> Self::Input<'_> {
        input
            .lines()
            .filter(|line| !line.is_empty())
            .map(|line| line.chars().collect())
            .collect()
    }

    fn part1(barcodes: &Self::Input<'_>) -> Self::Output1 {
        barcodes
            .iter()
            .map(|barcode| instructions_for_barcode(barcode))
            .sum()
    }

    fn part2(barcodes: &Self::Input<'_>) -> Self::Output2 {
        let barcode: Vec<_> = barcodes.iter().flatten().copied().collect();
        instructions_for_barcode(&barcode)
    }
}

aoc_utils::run!(2026, 4, Day04);

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    aoc_utils::solution_tests!(2026, 4, Day04, examples = [1, 2]);

    #[rstest]
    fn part1_test(data1: <Day04 as Solution>::Input<'_>) {
        assert_eq!(16, Day04::part1(&data1));
    }

    #[rstest]
    fn part2_test(data2: <Day04 as Solution>::Input<'_>) {
        assert_eq!(16, Day04::part2(&data2));
    }
}
