use aoc_utils::Solution;
use winnow::{
    Parser, Result,
    ascii::multispace0,
    combinator::{alt, delimited, preceded, repeat, separated_pair, terminated},
    token::one_of,
};

// The microwave can display at most 4 digits.
const LIMIT: usize = 10_000;

#[derive(Clone)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

fn parse_digit(input: &mut &str) -> Result<usize> {
    one_of('0'..='9')
        .map(|c| c as usize - b'0' as usize)
        .parse_next(input)
}

fn parse_append(input: &mut &str) -> Result<Button> {
    parse_digit.map(Button::Append).parse_next(input)
}

fn parse_multiply(input: &mut &str) -> Result<Button> {
    preceded('*', parse_digit)
        .map(Button::Multiply)
        .parse_next(input)
}

fn parse_divide(input: &mut &str) -> Result<Button> {
    preceded('/', parse_digit)
        .map(Button::Divide)
        .parse_next(input)
}

fn parse_replace(input: &mut &str) -> Result<Button> {
    separated_pair(parse_digit, "->", parse_digit)
        .map(|(old_digit, new_digit)| Button::Replace(old_digit, new_digit))
        .parse_next(input)
}

fn parse_octal(input: &mut &str) -> Result<Button> {
    "oct".value(Button::Octal).parse_next(input)
}

fn parse_backspace(input: &mut &str) -> Result<Button> {
    "bksp".value(Button::Backspace).parse_next(input)
}

fn parse_button(input: &mut &str) -> Result<Button> {
    preceded(
        multispace0,
        delimited(
            '[',
            alt((
                parse_replace,
                parse_octal,
                parse_backspace,
                parse_multiply,
                parse_divide,
                parse_append,
            )),
            ']',
        ),
    )
    .parse_next(input)
}

fn parse_input(input: &mut &str) -> Result<Vec<Button>> {
    terminated(repeat(0.., parse_button), multispace0).parse_next(input)
}

/// Reads `n` digit by digit in `base`, maps each digit, and reassembles them in base 10.
fn remap_digits(mut n: usize, base: usize, f: impl Fn(usize) -> usize) -> usize {
    let mut result = 0;
    let mut place = 1;
    loop {
        result += f(n % base) * place;
        place *= 10;
        n /= base;
        if n == 0 {
            return result;
        }
    }
}

impl Button {
    fn apply(&self, num: usize) -> usize {
        let new_num = match self {
            Button::Append(digit) => {
                if num == 0 {
                    *digit
                } else {
                    num * 10 + *digit
                }
            }
            Button::Multiply(factor) => num * factor,
            Button::Divide(divisor) => num / divisor,
            Button::Replace(old_digit, new_digit) => remap_digits(num, 10, |digit| {
                if digit == *old_digit {
                    *new_digit
                } else {
                    digit
                }
            }),
            Button::Octal => remap_digits(num, 8, |digit| digit),
            Button::Backspace => num / 10,
        };

        if new_num < LIMIT { new_num } else { num }
    }
}

struct Day05;

impl Solution for Day05 {
    type Input<'a> = Vec<Option<usize>>;
    type Output1 = usize;
    type Output2 = usize;

    fn process(input: &str) -> Self::Input<'_> {
        let buttons = parse_input
            .parse(input)
            .unwrap_or_else(|err| panic!("Couldn't parse input:\n{err}"));

        let mut steps: Vec<Option<usize>> = vec![None; LIMIT];
        let mut current = vec![0];
        for step in 1.. {
            let mut next = Vec::new();
            for &n in &current {
                for button in &buttons {
                    let m = button.apply(n);
                    if steps[m].is_none() {
                        steps[m] = Some(step);
                        next.push(m);
                    }
                }
            }
            if next.is_empty() {
                break;
            }
            current = next;
        }

        steps
    }

    fn part1(steps: &Self::Input<'_>) -> Self::Output1 {
        steps
            .iter()
            .enumerate()
            .filter(|(_, step)| step.is_some_and(|step| step <= 3))
            .map(|(number, _)| number)
            .sum()
    }

    fn part2(steps: &Self::Input<'_>) -> Self::Output2 {
        steps
            .iter()
            .enumerate()
            .filter(|(_, step)| step.is_some())
            .map(|(number, _)| number)
            .sum()
    }
}

aoc_utils::run!(2026, 5, Day05);

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    aoc_utils::solution_tests!(2026, 5, Day05, examples = [1]);

    #[rstest]
    fn part1_test(data1: <Day05 as Solution>::Input<'_>) {
        assert_eq!(4268, Day05::part1(&data1));
    }

    #[rstest]
    fn part2_test(data1: <Day05 as Solution>::Input<'_>) {
        assert_eq!(35_332_647, Day05::part2(&data1));
    }
}
