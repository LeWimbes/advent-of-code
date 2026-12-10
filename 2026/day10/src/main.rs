use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
};

use aoc_utils::{
    Solution,
    grid::{Direction, Grid, Pos},
};

struct Region {
    map: Grid<bool>,
    robots: Vec<Pos>,
    shelters: Vec<Pos>,
    distances: Grid<u64>,
}

impl Region {
    fn parse(input: &str) -> Self {
        let map = Grid::parse(input, |c| c);
        let robots = map
            .iter()
            .filter(|(_pos, c)| **c == '@')
            .map(|(pos, _c)| pos)
            .collect();
        let shelters = map
            .iter()
            .filter(|(_pos, c)| **c == 'S')
            .map(|(pos, _c)| pos)
            .collect();
        let map = map.map(|&c| c != '#');
        let distances = Grid::new(map.width(), map.height(), u64::MAX);
        let mut region = Region {
            map,
            robots,
            shelters,
            distances,
        };
        region.compute_distances();
        region
    }

    /// Computes for every tile the distance to the nearest shelter, with one BFS from all shelters.
    /// It's the exact answer for part 1 because the input splits each region into isolated mazes,
    /// each holding exactly one robot and one shelter.
    /// It's also a lower bound for part 2, because one instruction moves each robot at most one step closer to a shelter.
    fn compute_distances(&mut self) {
        let mut queue = VecDeque::new();
        for shelter in &self.shelters {
            self.distances[*shelter] = 0;
            queue.push_back(*shelter);
        }

        while let Some(pos) = queue.pop_front() {
            let dist = self.distances[pos];
            for neighbor in self.map.neighbors4(pos) {
                if self.map[neighbor] && self.distances[neighbor] > dist + 1 {
                    self.distances[neighbor] = dist + 1;
                    queue.push_back(neighbor);
                }
            }
        }
    }
}

/// Finds the fewest broadcast instructions that put every robot in a shelter, using A*.
fn broadcast_a_star(region: &Region) -> u64 {
    // One instruction moves each robot at most one step closer to a shelter,
    // so the largest remaining distance is a lower bound for the remaining instructions.
    let lower_bound = |robots: &[Pos]| {
        robots
            .iter()
            .map(|robot| region.distances[*robot])
            .max()
            .unwrap_or(0)
    };

    // The state is the positions of all robots; `cost` is the fewest instructions found so far to reach it.
    // The heap is ordered by cost plus lower bound.
    let mut cost = HashMap::new();
    cost.insert(region.robots.clone(), 0);

    let mut heap = BinaryHeap::new();
    heap.push(Reverse((
        lower_bound(&region.robots),
        0,
        region.robots.clone(),
    )));

    while let Some(Reverse((_priority, current_cost, current_robots))) = heap.pop() {
        // A cheaper way to this state was found after this entry was pushed.
        if current_cost > cost[&current_robots] {
            continue;
        }
        // The first goal state taken from the heap is reached in the fewest instructions.
        if lower_bound(&current_robots) == 0 {
            return current_cost;
        }

        for dir in Direction::ALL4 {
            let next_robots: Vec<Pos> = current_robots
                .iter()
                .map(|&robot| {
                    region
                        .map
                        .step(robot, dir)
                        .filter(|&next| region.map[next])
                        .unwrap_or(robot)
                })
                .collect();

            let next_cost = current_cost + 1;
            if next_cost < *cost.get(&next_robots).unwrap_or(&u64::MAX) {
                cost.insert(next_robots.clone(), next_cost);
                heap.push(Reverse((
                    next_cost + lower_bound(&next_robots),
                    next_cost,
                    next_robots,
                )));
            }
        }
    }

    panic!("The robots can never all be in a shelter at the same time");
}

struct Day10;

impl Solution for Day10 {
    type Input<'a> = Vec<Region>;
    type Output1 = u64;
    type Output2 = u64;

    fn process(input: &str) -> Self::Input<'_> {
        input.split("\n\n").map(Region::parse).collect()
    }

    fn part1(regions: &Self::Input<'_>) -> Self::Output1 {
        regions
            .iter()
            .map(|region| {
                region
                    .robots
                    .iter()
                    .map(|robot| region.distances[*robot])
                    .sum::<u64>()
            })
            .product()
    }

    fn part2(regions: &Self::Input<'_>) -> Self::Output2 {
        regions.iter().map(broadcast_a_star).product()
    }
}

aoc_utils::run!(2026, 10, Day10);

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    aoc_utils::solution_tests!(2026, 10, Day10, examples = [1]);

    #[rstest]
    fn part1_test(data1: <Day10 as Solution>::Input<'_>) {
        assert_eq!(48384, Day10::part1(&data1));
    }

    #[rstest]
    fn part2_test(data1: <Day10 as Solution>::Input<'_>) {
        assert_eq!(21 * 16 * 34, Day10::part2(&data1));
    }
}
