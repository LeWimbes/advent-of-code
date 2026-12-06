use std::cmp;

use aoc_utils::Solution;

fn build_grid(adj: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let side = adj.iter().filter(|n| !n.is_empty()).count().isqrt();

    let mut visited = vec![false; adj.len()];

    let corner = adj.iter().position(|edges| edges.len() == 2).unwrap();
    visited[corner] = true;

    let mut first_row = Vec::with_capacity(side);
    first_row.push(corner);
    for _c in 1..side {
        let last = *first_row.last().unwrap();
        let next = *adj[last]
            .iter()
            .find(|&&neighbor| !visited[neighbor] && adj[neighbor].len() <= 3)
            .unwrap();
        first_row.push(next);
        visited[next] = true;
    }

    let mut grid = Vec::with_capacity(side);
    grid.push(first_row);

    for r in 1..side {
        grid.push(
            grid[r - 1]
                .iter()
                .map(|&above| {
                    let below = *adj[above]
                        .iter()
                        .find(|&&neighbor| !visited[neighbor])
                        .unwrap();
                    visited[below] = true;
                    below
                })
                .collect(),
        );
    }

    grid
}

type Point = [isize; 2];
type Matrix = [[isize; 2]; 2];

const ORIENTATIONS: [Matrix; 8] = [
    [[1, 0], [0, 1]],   // Identity
    [[0, -1], [1, 0]],  // Rotate 90°
    [[-1, 0], [0, -1]], // Rotate 180°
    [[0, 1], [-1, 0]],  // Rotate 270°
    [[-1, 0], [0, 1]],  // Flip horizontally
    [[1, 0], [0, -1]],  // Flip vertically
    [[0, 1], [1, 0]],   // Reflect main diagonal
    [[0, -1], [-1, 0]], // Reflect other diagonal
];

struct Transformation {
    matrix: Matrix,
    translation: Point,
}

fn multiply_matrix_vector(matrix: &Matrix, vector: &Point) -> Point {
    [
        matrix[0][0] * vector[0] + matrix[0][1] * vector[1],
        matrix[1][0] * vector[0] + matrix[1][1] * vector[1],
    ]
}

impl Transformation {
    fn apply(&self, point: &Point) -> Point {
        let transformed = multiply_matrix_vector(&self.matrix, point);
        [
            transformed[0] + self.translation[0],
            transformed[1] + self.translation[1],
        ]
    }
}

fn get_target_coordinate_for(grid: &[Vec<usize>], target: [Point; 3], special: usize) -> String {
    let mut source: [Point; 3] = [[0; 2]; 3];
    let mut special_source: Point = [0; 2];

    for (row, row_data) in grid.iter().enumerate() {
        for (col, &light) in row_data.iter().enumerate() {
            match light {
                1 => source[0] = [row as isize, col as isize],
                2 => source[1] = [row as isize, col as isize],
                3 => source[2] = [row as isize, col as isize],
                // Only works because the special light is not one of 1, 2, or 3.
                x if x == special => special_source = [row as isize, col as isize],
                _ => {}
            }
        }
    }

    let transformation = ORIENTATIONS
        .into_iter()
        .find_map(|matrix| {
            let mapped = multiply_matrix_vector(&matrix, &source[0]);

            let transformation = Transformation {
                matrix,
                translation: [target[0][0] - mapped[0], target[0][1] - mapped[1]],
            };

            source
                .into_iter()
                .zip(target)
                .all(|(p, q)| transformation.apply(&p) == q)
                .then_some(transformation)
        })
        .unwrap();

    let special_target = transformation.apply(&special_source);
    format!("{},{}", special_target[0], special_target[1])
}

struct Day06;

impl Solution for Day06 {
    type Input<'a> = Vec<Vec<usize>>;
    type Output1 = usize;
    type Output2 = String;

    fn process(input: &str) -> Self::Input<'_> {
        let mut adj = Vec::new();
        for line in input.lines().filter(|line| !line.is_empty()) {
            let (from, to) = line.split_once('-').unwrap();
            let from = from.parse::<usize>().unwrap();
            let to: Vec<_> = to
                .split(',')
                .map(|to| to.parse::<usize>().unwrap())
                .collect();

            // Extend the adjacency list to accommodate the 'from' node and any 'to' nodes.
            let max_node = cmp::max(from, *to.iter().max().unwrap());
            if adj.len() <= max_node {
                adj.resize(max_node + 1, Vec::new());
            }

            // Add edges to the adjacency list in both directions (undirected graph) if they don't already exist.
            // Apparently, the input guarantees that there are no duplicate edges, so we can safely push without checking for duplicates.
            for &t in &to {
                adj[from].push(t);
                adj[t].push(from);
            }
        }

        build_grid(&adj)
    }

    fn part1(grid: &Self::Input<'_>) -> Self::Output1 {
        grid[grid.len() / 2][grid[0].len() / 2]
    }

    fn part2(grid: &Self::Input<'_>) -> Self::Output2 {
        get_target_coordinate_for(grid, [[47, 30], [29, 59], [56, 35]], 2026)
    }
}

aoc_utils::run!(2026, 6, Day06);

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    aoc_utils::solution_tests!(2026, 6, Day06, examples = [1]);

    #[rstest]
    fn part1_test(data1: <Day06 as Solution>::Input<'_>) {
        assert_eq!(6, Day06::part1(&data1));
    }

    #[rstest]
    fn part2_test(data1: <Day06 as Solution>::Input<'_>) {
        assert_eq!(
            "12,22",
            get_target_coordinate_for(&data1, [[11, 20], [10, 22], [12, 20]], 7)
        );
    }
}
