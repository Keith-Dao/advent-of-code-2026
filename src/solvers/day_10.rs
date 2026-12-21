//! The day 10 solver.

#![allow(unused)]

use super::{InputFileError, InputFileResult, Result};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::io::{BufRead, Seek, SeekFrom};

const CRYSTAL: u8 = b'#';
const ROBOT: u8 = b'@';
const SHELTER: u8 = b'S';

fn solve(grid: &Vec<String>) -> i64 {
    let robots = grid
        .iter()
        .enumerate()
        .flat_map(|(i, row)| {
            row.bytes()
                .enumerate()
                .filter(|(_, b)| *b == ROBOT)
                .map(move |(j, _)| (i, j))
        })
        .collect::<Vec<_>>();

    let mut result = 0;
    for robot in robots {
        let mut steps = 0;
        let mut queue = VecDeque::from([robot]);
        let mut visited = HashSet::from([robot]);
        let mut done = false;
        while !done && !queue.is_empty() {
            steps += 1;
            for _ in 0..queue.len() {
                let (i, j) = queue.pop_front().unwrap();

                for [d_i, d_j] in [0, -1, 0, 1, 0].array_windows() {
                    let n_i = (i as isize + d_i) as usize;
                    let n_j = (j as isize + d_j) as usize;
                    let c = grid[n_i].as_bytes()[n_j];
                    if c == CRYSTAL {
                        continue;
                    }

                    if c == SHELTER {
                        result += steps;
                        done = true;
                        break;
                    }

                    if (visited.contains(&(n_i, n_j))) {
                        continue;
                    }
                    visited.insert((n_i, n_j));
                    queue.push_back((n_i, n_j));
                }
            }
        }
    }
    result
}

fn solve_parallel(grid: &Vec<String>) -> i64 {
    let m = grid.len();
    let n = grid[0].len();

    let robots = grid
        .iter()
        .enumerate()
        .flat_map(|(i, row)| {
            row.bytes()
                .enumerate()
                .filter(|(_, b)| *b == ROBOT)
                .map(move |(j, _)| (i, j))
        })
        .collect::<Vec<_>>();

    let shelters = grid
        .iter()
        .enumerate()
        .flat_map(|(i, row)| {
            row.bytes()
                .enumerate()
                .filter(|(_, b)| *b == SHELTER)
                .map(move |(j, _)| (i, j))
        })
        .collect::<Vec<_>>();

    let mut distance_to_shelter = vec![vec![i64::MAX; n]; m];
    for (robot_i, &shelter) in shelters.iter().enumerate() {
        let mut steps = 0;
        let mut queue = VecDeque::from([shelter]);
        let mut visited = HashSet::from([shelter]);
        while !queue.is_empty() {
            for _ in 0..queue.len() {
                let (i, j) = queue.pop_front().unwrap();
                distance_to_shelter[i][j] = steps;

                for [d_i, d_j] in [0, -1, 0, 1, 0].array_windows() {
                    let n_i = (i as isize + d_i) as usize;
                    let n_j = (j as isize + d_j) as usize;
                    let c = grid[n_i].as_bytes()[n_j];
                    if c == CRYSTAL {
                        continue;
                    }

                    if (visited.contains(&(n_i, n_j))) {
                        continue;
                    }
                    visited.insert((n_i, n_j));
                    queue.push_back((n_i, n_j));
                }
            }

            steps += 1;
        }
    }

    let estimate_remaining_cost = |robots: &Vec<(usize, usize)>| -> i64 {
        robots
            .iter()
            .map(|&(i, j)| distance_to_shelter[i][j])
            .max()
            .unwrap()
    };

    let cost = estimate_remaining_cost(&robots);

    let mut heap = BinaryHeap::from([Reverse((cost, 0, robots.clone()))]);
    let mut visited = HashMap::from([(robots, 0)]);
    while let Some(Reverse((_, steps, robots))) = heap.pop() {
        if robots
            .iter()
            .all(|&(i, j)| grid[i].as_bytes()[j] == SHELTER)
        {
            return steps as _;
        }

        for [d_i, d_j] in [0, -1, 0, 1, 0].array_windows() {
            let new_robots = robots
                .iter()
                .map(|&(i, j)| {
                    let n_i = (i as isize + d_i) as usize;
                    let n_j = (j as isize + d_j) as usize;
                    let c = grid[n_i].as_bytes()[n_j];
                    if c == CRYSTAL { (i, j) } else { (n_i, n_j) }
                })
                .collect::<Vec<_>>();

            let new_cost = steps + 1 + estimate_remaining_cost(&new_robots);

            if let Some(&old_cost) = visited.get(&new_robots)
                && old_cost <= new_cost
            {
                continue;
            }

            visited.insert(new_robots.clone(), new_cost);
            heap.push(Reverse((new_cost, steps + 1, new_robots)));
        }
    }

    -1
}

/// Day 10 solver.
pub struct Solver<R> {
    reader: R,
}

impl<R> super::Solver<R> for Solver<R>
where
    R: BufRead + Seek,
{
    fn new(reader: R) -> Self {
        Self { reader }
    }

    fn reset_reader(&mut self) -> InputFileResult<()> {
        self.reader.seek(SeekFrom::Start(0))?;

        Ok(())
    }

    fn day() -> u8 {
        10
    }

    fn part_1(&mut self) -> Result<String> {
        let mut result = 1;
        let mut grid = Vec::new();
        for line in self.reader.by_ref().lines() {
            let line = line.map_err(InputFileError::from)?;
            if line.is_empty() {
                result *= solve(&grid);
                grid.clear();
                continue;
            }

            grid.push(line);
        }

        if !grid.is_empty() {
            result *= solve(&grid);
        }

        Ok(result.to_string())
    }

    fn part_2(&mut self) -> Result<String> {
        let mut result = 1;
        let mut grid = Vec::new();
        for line in self.reader.by_ref().lines() {
            let line = line.map_err(InputFileError::from)?;
            if line.is_empty() {
                result *= solve_parallel(&grid);
                grid.clear();
                continue;
            }

            grid.push(line);
        }

        if !grid.is_empty() {
            result *= solve_parallel(&grid);
        }

        Ok(result.to_string())
    }
}

#[cfg(test)]
mod tests {
    use dedent::dedent;
    use rstest::rstest;
    use std::io;

    use crate::solvers::Solver as _;

    use super::*;

    #[rstest]
    #[case(
        dedent!("
            ###################
            #@#...#@....#@....#
            #.#.#.#.###.#.#####
            #...#.#.#.#.#.#...#
            #.#####.#.#.#.#.#.#
            #....S#...#S#...#S#
            ###################
        "),
        "28"
    )]
    #[case(
        dedent!("
            ###################
            #@#...#@....#@....#
            #.#.#.#.###.#.#####
            #...#.#.#.#.#.#...#
            #.#####.#.#.#.#.#.#
            #....S#...#S#...#S#
            ###################

            #########################
            #@..#.#@....#@..#.#@....#
            #.###.#.#####.#.#.#####.#
            #.....#.#...#.#.#.#.#...#
            #####.#.#.###.###.#.#.###
            #....S#....S#....S#....S#
            #########################

            #########################
            #@..#...#@....#.#@......#
            #.#.#.#.#.#####.#.#.#####
            #.#...#.#.#.....#.#.....#
            #.#######.#.###.#.#####.#
            #...#...#.#...#.#.#...#.#
            #.#.#.###.###.#.#.###.#.#
            #.#....S#.....#S#...#..S#
            #########################
        "),
        "48384"
    )]
    fn test_part_1(#[case] input: &str, #[case] expected: &str) {
        let reader = io::Cursor::new(input);
        let mut solver = Solver::new(reader);

        let result = solver.part_1().expect("Solver should not fail.");

        assert_eq!(expected, result);
    }

    #[rstest]
    #[case(
        dedent!("
            ###################
            #@#...#@....#@....#
            #.#.#.#.###.#.#####
            #...#.#.#.#.#.#...#
            #.#####.#.#.#.#.#.#
            #....S#...#S#...#S#
            ###################
        "),
        "21",
    )]
    fn test_part_2(#[case] input: &str, #[case] expected: &str) {
        let reader = io::Cursor::new(input);
        let mut solver = Solver::new(reader);

        let result = solver.part_2().expect("Solver should not fail.");

        assert_eq!(expected, result);
    }
}
