use std::collections::HashMap;

use aoc_utils::Solution as AocSolution;
use good_lp::{
    Constraint, Expression, ProblemVariables, Solution, SolverModel, Variable, constraint,
    default_solver, solvers::microlp::MicroLpSolution, variable,
};
use winnow::{
    Parser, Result,
    ascii::{alpha1, digit1, multispace0},
    combinator::{alt, opt, preceded, repeat, separated_pair, terminated},
    token::one_of,
};

enum Instruction<'a> {
    Coordinate(i32, i32),
    Offset(i32, i32, &'a str),
    Between(&'a str, &'a str),
}

/// Parses a signed decimal integer, including `+0` and `-0`,
/// which are not supported by [`winnow::ascii::dec_int`].
fn parse_dec_int(input: &mut &str) -> Result<i32> {
    (opt(one_of(['+', '-'])), digit1)
        .take()
        .try_map(str::parse::<i32>)
        .parse_next(input)
}

fn parse_coordinate<'a>(input: &mut &'a str) -> Result<Instruction<'a>> {
    preceded("at ", separated_pair(parse_dec_int, ",", parse_dec_int))
        .map(|(x, y)| Instruction::Coordinate(x, y))
        .parse_next(input)
}

fn parse_offset<'a>(input: &mut &'a str) -> Result<Instruction<'a>> {
    separated_pair(
        separated_pair(parse_dec_int, ",", parse_dec_int),
        " from ",
        alpha1,
    )
    .map(|((dx, dy), location)| Instruction::Offset(dx, dy, location))
    .parse_next(input)
}

fn parse_between<'a>(input: &mut &'a str) -> Result<Instruction<'a>> {
    preceded("between ", separated_pair(alpha1, " and ", alpha1))
        .map(|(loc1, loc2)| Instruction::Between(loc1, loc2))
        .parse_next(input)
}

fn parse_location<'a>(input: &mut &'a str) -> Result<(&'a str, Instruction<'a>)> {
    preceded(
        multispace0,
        separated_pair(
            alpha1,
            " is ",
            alt((parse_coordinate, parse_offset, parse_between)),
        ),
    )
    .parse_next(input)
}

fn position<'a>(
    solution: &MicroLpSolution,
    vars_map: &HashMap<&'a str, (Variable, Variable)>,
    location: &'a str,
) -> String {
    format!(
        "{},{}",
        solution.value(vars_map[location].0).round() as i32,
        solution.value(vars_map[location].1).round() as i32
    )
}

struct Day07;

impl AocSolution for Day07 {
    type Input<'a> = (MicroLpSolution, HashMap<&'a str, (Variable, Variable)>);
    type Output1 = String;
    type Output2 = String;

    fn process(input: &str) -> Self::Input<'_> {
        let mut vars = ProblemVariables::new();
        let mut vars_map: HashMap<&str, (Variable, Variable)> = HashMap::new();
        let mut constraints: Vec<Constraint> = Vec::new();

        let input: Vec<(&str, Instruction)> = terminated(repeat(0.., parse_location), multispace0)
            .parse(input)
            .unwrap_or_else(|err| panic!("Couldn't parse input:\n{err}"));

        let mut var_for = |location| -> (Variable, Variable) {
            *vars_map.entry(location).or_insert_with(|| {
                let var_x = vars.add(variable());
                let var_y = vars.add(variable());
                (var_x, var_y)
            })
        };

        for (location, instruction) in input {
            let (x_var, y_var) = var_for(location);

            match instruction {
                Instruction::Coordinate(x, y) => {
                    constraints.push(constraint!(x_var == x));
                    constraints.push(constraint!(y_var == y));
                }
                Instruction::Offset(dx, dy, from_location) => {
                    let (from_x_var, from_y_var) = var_for(from_location);
                    constraints.push(constraint!(x_var == from_x_var + dx));
                    constraints.push(constraint!(y_var == from_y_var + dy));
                }
                Instruction::Between(loc1, loc2) => {
                    let (loc1_x_var, loc1_y_var) = var_for(loc1);
                    let (loc2_x_var, loc2_y_var) = var_for(loc2);
                    constraints.push(constraint!(x_var == (loc1_x_var + loc2_x_var) / 2));
                    constraints.push(constraint!(y_var == (loc1_y_var + loc2_y_var) / 2));
                }
            }
        }

        // We only need a feasible solution, not an optimal one.
        // Minimizing a location's coordinates made microlp report `Unbounded`.
        // A constant objective can't be unbounded.
        let problem = vars
            .minimise(Expression::from(0))
            .using(default_solver)
            .with_all(constraints);

        (problem.solve().unwrap(), vars_map)
    }

    fn part1((solution, vars_map): &Self::Input<'_>) -> Self::Output1 {
        position(solution, vars_map, "SHOVEL")
    }

    fn part2((solution, vars_map): &Self::Input<'_>) -> Self::Output2 {
        position(solution, vars_map, "X")
    }
}

aoc_utils::run!(2026, 7, Day07);

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    aoc_utils::solution_tests!(2026, 7, Day07, examples = [1]);

    #[rstest]
    fn part1_test(data1: <Day07 as AocSolution>::Input<'_>) {
        assert_eq!("10185,13797", Day07::part1(&data1));
    }
}
