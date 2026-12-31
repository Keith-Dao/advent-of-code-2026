//! The day 10 solver.

use super::{InputFileResult, Result};
use hash::U128HashMap;
use std::cmp::Reverse;
use std::collections::hash_map::Entry;
use std::collections::{BinaryHeap, VecDeque};
use std::io::{BufRead, Seek, SeekFrom};

/// Module for the custom hash.
mod hash {
    use std::collections::HashMap;
    use std::hash::{BuildHasher, Hasher};

    /// A simple hash for u128.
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

    /// The builder for the simple u128 hasher.
    #[derive(Default)]
    pub(super) struct BuildU128Hasher;

    impl BuildHasher for BuildU128Hasher {
        type Hasher = U128Hasher;

        fn build_hasher(&self) -> Self::Hasher {
            U128Hasher { state: 0 }
        }
    }

    /// The type alias for a hashmap using the simple u128 hasher.
    pub(super) type U128HashMap<V> = HashMap<u128, V, BuildU128Hasher>;
}

/// The crystal byte.
const CRYSTAL: u8 = b'#';
/// The robot byte.
const ROBOT: u8 = b'@';
/// The shelter byte.
const SHELTER: u8 = b'S';

/// Loads the next grid from the input as a flattened string, returning the row length for the
/// grid.
///
/// Assumptions:
///
/// Assumes that each grid is separated by exactly one empty new line.
///
/// Errors:
///
/// Returns `Err` if:
/// - The file does not exist or could not be read.
fn load_next_grid<R: BufRead>(reader: &mut R, grid: &mut String) -> InputFileResult<usize> {
    grid.clear();

    let mut row_length = 0;
    let mut last_length = 0;
    while reader.read_line(grid)? > 0 {
        grid.truncate(grid.trim_end().len());
        if grid.len() == last_length {
            break;
        }

        if row_length == 0 {
            row_length = grid.len();
        }

        last_length = grid.len();
    }

    Ok(row_length)
}

/// Extracts all locations for the target byte in the flattened grid.
fn find_all_locations_of(grid: &str, target: u8) -> Vec<usize> {
    grid.bytes()
        .enumerate()
        .filter(|&(_, c)| c == target)
        .map(|(i, _)| i)
        .collect()
}

/// Gets all adjacent direction changes for a flattened grid.
fn get_direction_changes(row_length: usize) -> [isize; 4] {
    let n = row_length as isize;
    [1, -1, n, -n]
}

/// Solve one grid of part 1.
fn solve_part_1(grid: &str, row_length: usize) -> i64 {
    let robots = find_all_locations_of(grid, ROBOT);

    let mut result = 0;
    let mut visited = vec![false; grid.len()];
    for robot in robots {
        let mut steps = 0;
        let mut queue = VecDeque::from([robot]);
        visited[robot] = true;
        let mut done = false;
        while !done && !queue.is_empty() {
            steps += 1;
            for _ in 0..queue.len() {
                let i = queue.pop_front().expect("Length is checked in loop.");

                for d_i in get_direction_changes(row_length) {
                    let n_i = i.wrapping_add_signed(d_i);
                    let c = grid.as_bytes()[n_i];
                    if c == CRYSTAL {
                        continue;
                    }

                    if c == SHELTER {
                        result += steps;
                        done = true;
                        break;
                    }

                    if visited[n_i] {
                        continue;
                    }

                    visited[n_i] = true;
                    queue.push_back(n_i);
                }
            }
        }
    }

    result
}

/// Solve one grid of part 2.
fn solve_part_2(grid: &str, row_length: usize) -> i64 {
    let num_rows = grid.len() / row_length;

    let robots = find_all_locations_of(grid, ROBOT);
    let num_robots = robots.len();
    let shelters = find_all_locations_of(grid, SHELTER);

    // All robots start in the top-left most position in a room. Every room in the same grid has the
    // same length and height. For the inputs, the state can safely encoded in a 128 bit number.
    // Since the first row is always blocked, the encoded state can have the row index offset by -1.
    let room_width = robots[1] - robots[0];
    let shift_amount = (room_width * (num_rows - 1) - 1).ilog2() + 1;
    let mask = (1 << shift_amount) - 1;
    assert!(shift_amount * (num_robots as u32) <= u128::BITS);
    let convert_coordinate_to_state = |coordinates: &[usize]| -> u128 {
        let mut result = 0;
        let mut offset = row_length;
        for flat_i in coordinates.into_iter().rev() {
            let i = flat_i / row_length;
            let j = flat_i % row_length;
            offset -= room_width;
            result <<= shift_amount;
            result |= ((i - 1) * room_width + j - offset) as u128;
        }

        result
    };
    let convert_state_to_coordinate = |result: &mut Vec<usize>, mut state: u128| {
        result.clear();

        let mut offset = 1;
        for _ in 0..num_robots {
            let robot_state = (state & mask) as usize;
            state >>= shift_amount;
            let i = robot_state / room_width + 1;
            let j = (robot_state % room_width) + offset;
            result.push(i * row_length + j);
            offset += room_width;
        }
    };

    let initial_robot_state = convert_coordinate_to_state(&robots);
    let target_state = convert_coordinate_to_state(&shelters);

    let mut distance_to_shelter = vec![i64::MAX; grid.len()];
    let mut visited = vec![false; grid.len()];
    for shelter in shelters {
        let mut steps = 0;
        let mut queue = VecDeque::from([shelter]);
        visited[shelter] = true;
        while !queue.is_empty() {
            for _ in 0..queue.len() {
                let i = queue.pop_front().expect("Length is checked in loop.");
                distance_to_shelter[i] = steps;

                for d_i in get_direction_changes(row_length) {
                    let n_i = i.wrapping_add_signed(d_i);
                    let c = grid.as_bytes()[n_i];
                    if c == CRYSTAL {
                        continue;
                    }

                    if visited[n_i] {
                        continue;
                    }

                    visited[n_i] = true;
                    queue.push_back(n_i);
                }
            }

            steps += 1;
        }
    }

    let estimate_remaining_cost = |robots: &[usize]| -> i64 {
        robots
            .iter()
            .map(|&i| distance_to_shelter[i])
            .max()
            .expect("There is at least one robot.")
    };

    let mut visited = U128HashMap::default();
    visited.insert(initial_robot_state, 0);
    let mut heap = BinaryHeap::from([Reverse((
        estimate_remaining_cost(&robots),
        0,
        initial_robot_state,
    ))]);

    let mut robots = Vec::with_capacity(num_robots);
    let mut new_robots = Vec::with_capacity(num_robots);

    while let Some(Reverse((_, steps, state))) = heap.pop() {
        if state == target_state {
            return steps;
        }

        convert_state_to_coordinate(&mut robots, state);
        let steps = steps + 1;

        for d_i in get_direction_changes(row_length) {
            new_robots.clear();
            new_robots.extend(robots.iter().map(|&i| {
                let n_i = i.wrapping_add_signed(d_i);
                let c = grid.as_bytes()[n_i];
                if c == CRYSTAL { i } else { n_i }
            }));

            let new_cost = steps + estimate_remaining_cost(&new_robots);
            let new_state = convert_coordinate_to_state(&new_robots);
            match visited.entry(new_state) {
                Entry::Occupied(mut entry) => {
                    if *entry.get() <= steps {
                        continue;
                    }

                    *entry.get_mut() = steps;
                }
                Entry::Vacant(entry) => {
                    entry.insert(steps);
                }
            }
            heap.push(Reverse((new_cost, steps, new_state)));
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
        let mut grid = String::new();
        while let n = load_next_grid(&mut self.reader, &mut grid)?
            && n > 0
        {
            result *= solve_part_1(&grid, n);
        }

        Ok(result.to_string())
    }

    fn part_2(&mut self) -> Result<String> {
        let mut result = 1;
        let mut grid = String::new();
        while let n = load_next_grid(&mut self.reader, &mut grid)?
            && n > 0
        {
            result *= solve_part_2(&grid, n);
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
