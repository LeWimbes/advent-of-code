use aoc_utils::{
    Solution,
    grid::{Grid, Pos},
};

struct Day03;

impl Solution for Day03 {
    type Input<'a> = (Grid<bool>, Vec<Pos>);
    type Output1 = u64;
    type Output2 = u64;

    fn process(input: &str) -> Self::Input<'_> {
        let grid = Grid::parse(input, |c| match c {
            '#' => true,
            '.' => false,
            _ => panic!("Invalid character: {c}"),
        });
        let trees = grid
            .iter()
            .filter(|(_, tree)| **tree)
            .map(|(pos, _)| pos)
            .collect();
        (grid, trees)
    }

    fn part1((grid, trees): &Self::Input<'_>) -> Self::Output1 {
        let mut square_count = 0;

        for pos in trees {
            let mut east = grid.offset(*pos, 1, 0);
            let mut south = grid.offset(*pos, 0, 1);
            let mut south_east = grid.offset(*pos, 1, 1);

            while let (Some(e), Some(s), Some(se)) = (east, south, south_east) {
                if grid[e] && grid[s] && grid[se] {
                    square_count += 1;
                }
                east = grid.offset(e, 1, 0);
                south = grid.offset(s, 0, 1);
                south_east = grid.offset(se, 1, 1);
            }
        }
        square_count
    }

    fn part2((grid, trees): &Self::Input<'_>) -> Self::Output2 {
        let mut square_count = 0;

        for pos1 in trees {
            for pos2 in trees
                .iter()
                .filter(|pos2| pos2.x > pos1.x && pos2.y >= pos1.y)
            {
                let dx = pos2.x - pos1.x;
                let dy = pos2.y - pos1.y;
                let pos3 = grid.offset(*pos1, -(dy as isize), dx as isize);
                let pos4 = grid.offset(*pos2, -(dy as isize), dx as isize);

                if let (Some(pos3), Some(pos4)) = (pos3, pos4)
                    && grid[pos3]
                    && grid[pos4]
                {
                    square_count += 1;
                }
            }
        }

        square_count
    }
}

aoc_utils::run!(2026, 3, Day03);

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    aoc_utils::solution_tests!(
        2026,
        3,
        Day03,
        examples = [
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18
        ]
    );

    #[rstest]
    fn part1_test1(data1: <Day03 as Solution>::Input<'_>) {
        assert_eq!(1, Day03::part1(&data1));
    }

    #[rstest]
    fn part1_test2(data2: <Day03 as Solution>::Input<'_>) {
        assert_eq!(1, Day03::part1(&data2));
    }

    #[rstest]
    fn part1_test3(data3: <Day03 as Solution>::Input<'_>) {
        assert_eq!(1, Day03::part1(&data3));
    }

    #[rstest]
    fn part1_test4(data4: <Day03 as Solution>::Input<'_>) {
        assert_eq!(1, Day03::part1(&data4));
    }

    #[rstest]
    fn part1_test5(data5: <Day03 as Solution>::Input<'_>) {
        assert_eq!(2, Day03::part1(&data5));
    }

    #[rstest]
    fn part1_test6(data6: <Day03 as Solution>::Input<'_>) {
        assert_eq!(2, Day03::part1(&data6));
    }

    #[rstest]
    fn part1_test7(data7: <Day03 as Solution>::Input<'_>) {
        assert_eq!(2, Day03::part1(&data7));
    }

    #[rstest]
    fn part1_test8(data8: <Day03 as Solution>::Input<'_>) {
        assert_eq!(2, Day03::part1(&data8));
    }

    #[rstest]
    fn part1_test9(data9: <Day03 as Solution>::Input<'_>) {
        assert_eq!(5, Day03::part1(&data9));
    }

    #[rstest]
    fn part1_test10(data10: <Day03 as Solution>::Input<'_>) {
        assert_eq!(30, Day03::part1(&data10));
    }

    #[rstest]
    fn part2_test1(data11: <Day03 as Solution>::Input<'_>) {
        assert_eq!(1, Day03::part2(&data11));
    }

    #[rstest]
    fn part2_test2(data12: <Day03 as Solution>::Input<'_>) {
        assert_eq!(1, Day03::part2(&data12));
    }

    #[rstest]
    fn part2_test3(data13: <Day03 as Solution>::Input<'_>) {
        assert_eq!(1, Day03::part2(&data13));
    }

    #[rstest]
    fn part2_test4(data14: <Day03 as Solution>::Input<'_>) {
        assert_eq!(1, Day03::part2(&data14));
    }

    #[rstest]
    fn part2_test5(data15: <Day03 as Solution>::Input<'_>) {
        assert_eq!(6, Day03::part2(&data15));
    }

    #[rstest]
    fn part2_test6(data16: <Day03 as Solution>::Input<'_>) {
        assert_eq!(6, Day03::part2(&data16));
    }

    #[rstest]
    fn part2_test7(data17: <Day03 as Solution>::Input<'_>) {
        assert_eq!(5, Day03::part2(&data17));
    }

    #[rstest]
    fn part2_test8(data18: <Day03 as Solution>::Input<'_>) {
        assert_eq!(196, Day03::part2(&data18));
    }
}
