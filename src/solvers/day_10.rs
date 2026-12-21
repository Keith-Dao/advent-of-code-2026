//! The day 10 solver.

use super::{InputFileError, InputFileResult, Result};
use hash::U128HashMap;
use std::cmp::Reverse;
use std::collections::hash_map::Entry;
use std::collections::{BinaryHeap, VecDeque};
use std::io::{BufRead, Seek, SeekFrom};

/// Module for the custom hash.
mod hash {
    use std::collections::HashMap;
    use std::hash::{BuildHasher, Hasher};

    /// A simple hash for u64.
    pub(super) struct U128Hasher {
        state: u64,
    }

    impl Hasher for U128Hasher {
        fn write(&mut self, _bytes: &[u8]) {
            panic!("Invalid usage. Please use write_u128.")
        }

        fn write_u128(&mut self, i: u128) {
            let high = (i >> 64) as u64;
            let low = i as u64;

            let mut x = high ^ ((low << 31) | (low >> 33));

            // SplitMix64 finalizer for strong bit avalanche
            x ^= x >> 30;
            x = x.wrapping_mul(0xbf58476d1ce4e5b9);
            x ^= x >> 27;
            x = x.wrapping_mul(0x94d049bb133111eb);
            x ^= x >> 31;

            self.state = x;
        }

        fn finish(&self) -> u64 {
            self.state
        }
    }

    /// The builder for the simple u64 hasher.
    #[derive(Default)]
    pub(super) struct BuildU128Hasher;

    impl BuildHasher for BuildU128Hasher {
        type Hasher = U128Hasher;

        fn build_hasher(&self) -> Self::Hasher {
            U128Hasher { state: 0 }
        }
    }

    /// The type alias for a hashmap using the simple u64 hasher.
    pub(super) type U128HashMap<V> = HashMap<u128, V, BuildU128Hasher>;
}

const CRYSTAL: u8 = b'#';
const ROBOT: u8 = b'@';
const SHELTER: u8 = b'S';

fn get_locations(grid: &[String], target: u8) -> Vec<(usize, usize)> {
    grid.iter()
        .enumerate()
        .flat_map(|(i, row)| {
            row.bytes()
                .enumerate()
                .filter(|&(_, b)| b == target)
                .map(move |(j, _)| (i, j))
        })
        .collect()
}

fn solve(grid: &[String]) -> i64 {
    let m = grid.len();
    let n = grid[0].len();

    let robots = get_locations(grid, ROBOT);

    let mut result = 0;
    let mut visited = vec![vec![false; n]; m];
    for robot in robots {
        let mut steps = 0;
        let mut queue = VecDeque::from([robot]);
        visited[robot.0][robot.1] = true;
        let mut done = false;
        while !done && !queue.is_empty() {
            steps += 1;
            for _ in 0..queue.len() {
                let (i, j) = queue.pop_front().unwrap();

                for &[d_i, d_j] in [0, -1, 0, 1, 0].array_windows() {
                    let n_i = i.wrapping_add_signed(d_i);
                    let n_j = j.wrapping_add_signed(d_j);
                    let c = grid[n_i].as_bytes()[n_j];
                    if c == CRYSTAL {
                        continue;
                    }

                    if c == SHELTER {
                        result += steps;
                        done = true;
                        break;
                    }

                    if visited[n_i][n_j] {
                        continue;
                    }

                    visited[n_i][n_j] = true;
                    queue.push_back((n_i, n_j));
                }
            }
        }
    }

    result
}

fn solve_parallel(grid: &[String]) -> i64 {
    let m = grid.len();
    let n = grid[0].len();

    let robots = get_locations(grid, ROBOT);
    let num_robots = robots.len();
    let shelters = get_locations(grid, SHELTER);

    // All robots start in the top-left most position in a room. Every room in the same grid has the
    // same length and height. For the inputs, the state can safely encoded in a 128 bit number.
    // Since the first row is always blocked, the encoded state can have the row index offset by -1.
    let room_width = robots[1].1 - robots[0].1;
    let shift_amount = (room_width * (m - 1) - 1).ilog2() + 1;
    let mask = (1 << shift_amount) - 1;
    assert!(shift_amount * (num_robots as u32) <= u128::BITS);
    let convert_coordinate_to_state = |coordinates: &Vec<(usize, usize)>| -> u128 {
        let mut result = 0;
        let mut offset = 1;
        for (i, j) in coordinates {
            result <<= shift_amount;
            result |= ((i - 1) * room_width + j - offset) as u128;
            offset += room_width;
        }

        result
    };
    let convert_state_to_coordinate = |mut state: u128| -> Vec<(usize, usize)> {
        let mut result = Vec::with_capacity(num_robots);
        let mut offset = 1 + num_robots * room_width;
        for _ in 0..num_robots {
            let robot_state = (state & mask) as usize;
            state >>= shift_amount;
            offset -= room_width;
            let i = robot_state / room_width + 1;
            let j = (robot_state % room_width) + offset;
            result.push((i, j));
        }
        result.reverse();

        result
    };

    let initial_robot_state = convert_coordinate_to_state(&robots);
    let target_state = convert_coordinate_to_state(&shelters);

    let mut distance_to_shelter = vec![vec![i64::MAX; n]; m];
    let mut visited = vec![vec![false; n]; m];
    for shelter in shelters {
        let mut steps = 0;
        let mut queue = VecDeque::from([shelter]);
        visited[shelter.0][shelter.1] = true;
        while !queue.is_empty() {
            for _ in 0..queue.len() {
                let (i, j) = queue.pop_front().unwrap();
                distance_to_shelter[i][j] = steps;

                for &[d_i, d_j] in [0, -1, 0, 1, 0].array_windows() {
                    let n_i = i.wrapping_add_signed(d_i);
                    let n_j = j.wrapping_add_signed(d_j);
                    let c = grid[n_i].as_bytes()[n_j];
                    if c == CRYSTAL {
                        continue;
                    }

                    if visited[n_i][n_j] {
                        continue;
                    }

                    visited[n_i][n_j] = true;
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

    let mut visited = U128HashMap::default();
    visited.insert(initial_robot_state, 0);
    let mut heap = BinaryHeap::from([Reverse((
        estimate_remaining_cost(&robots),
        0,
        initial_robot_state,
    ))]);
    while let Some(Reverse((_, steps, state))) = heap.pop() {
        if state == target_state {
            return steps;
        }

        let robots = convert_state_to_coordinate(state);

        for &[d_i, d_j] in [0, -1, 0, 1, 0].array_windows() {
            let new_robots = robots
                .iter()
                .map(|&(i, j)| {
                    let n_i = i.wrapping_add_signed(d_i);
                    let n_j = j.wrapping_add_signed(d_j);
                    let c = grid[n_i].as_bytes()[n_j];
                    if c == CRYSTAL { (i, j) } else { (n_i, n_j) }
                })
                .collect::<Vec<_>>();

            let new_cost = steps + 1 + estimate_remaining_cost(&new_robots);
            let new_state = convert_coordinate_to_state(&new_robots);
            match visited.entry(new_state) {
                Entry::Occupied(mut entry) => {
                    if *entry.get() <= new_cost {
                        continue;
                    }

                    *entry.get_mut() = new_cost;
                }
                Entry::Vacant(entry) => {
                    entry.insert(new_cost);
                }
            }
            heap.push(Reverse((new_cost, steps + 1, new_state)));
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
