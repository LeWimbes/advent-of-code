use aoc_utils::Solution;
use winnow::{
    Parser, Result,
    ascii::{dec_int, multispace0},
    combinator::{alt, opt, preceded, repeat, separated_pair, terminated},
};

enum Condition {
    Greater(i64),
    Less(i64),
}

impl Condition {
    fn eval(&self, acc: i64) -> bool {
        match self {
            Self::Greater(threshold) => acc > *threshold,
            Self::Less(threshold) => acc < *threshold,
        }
    }
}

enum Instruction {
    Add(i64, Option<Condition>),
    Sub(i64, Option<Condition>),
}

impl Instruction {
    fn eval(&self, acc: i64) -> i64 {
        match self {
            Self::Add(amount, None) => acc + amount,
            Self::Add(amount, Some(cond)) => {
                if cond.eval(acc) {
                    acc + amount
                } else {
                    acc
                }
            }
            Self::Sub(amount, None) => amount - acc,
            Self::Sub(amount, Some(cond)) => {
                if cond.eval(acc) {
                    amount - acc
                } else {
                    acc
                }
            }
        }
    }
}

fn parse_condition(input: &mut &str) -> Result<Option<Condition>> {
    opt(preceded(
        " if acc ",
        alt((
            preceded("> ", dec_int).map(Condition::Greater),
            preceded("< ", dec_int).map(Condition::Less),
        )),
    ))
    .parse_next(input)
}

fn parse_instruction(input: &mut &str) -> Result<Instruction> {
    preceded(
        (multispace0, "acc = "),
        alt((
            preceded("acc + ", (dec_int, parse_condition))
                .map(|(amount, condition)| Instruction::Add(amount, condition)),
            separated_pair(dec_int, " - acc", parse_condition)
                .map(|(amount, condition)| Instruction::Sub(amount, condition)),
        )),
    )
    .parse_next(input)
}

struct Day11;

impl Solution for Day11 {
    type Input<'a> = Vec<Instruction>;
    type Output1 = i64;
    type Output2 = i64;

    fn process(input: &str) -> Self::Input<'_> {
        terminated(repeat(0.., parse_instruction), multispace0)
            .parse(input)
            .unwrap_or_else(|err| panic!("Couldn't parse input:\n{err}"))
    }

    fn part1(instructions: &Self::Input<'_>) -> Self::Output1 {
        instructions.iter().fold(2026, |acc, instr| instr.eval(acc))
    }

    fn part2(_instructions: &Self::Input<'_>) -> Self::Output2 {
        todo!()
    }
}

aoc_utils::run!(2026, 11, Day11);

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    aoc_utils::solution_tests!(2026, 11, Day11, examples = [1]);

    #[rstest]
    fn part1_test(data1: <Day11 as Solution>::Input<'_>) {
        assert_eq!(3545, Day11::part1(&data1));
    }

    #[rstest]
    fn part2_test(data1: <Day11 as Solution>::Input<'_>) {
        assert_eq!(40, Day11::part2(&data1));
    }
}
