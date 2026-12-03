//! The day 3 solver.

use super::Result;
use std::collections::HashSet;
use std::io::BufRead;

/// The tree character in the input.
const TREE: u8 = b'#';

/// Convert a 2d index into its flattened index.
const fn flatten_index(i: isize, j: isize, row_length: usize) -> usize {
    i as usize * row_length + j as usize
}

/// Day 3 solver.
pub struct Solver;

impl super::Solver for Solver {
    fn day() -> u8 {
        3
    }

    fn part_1<R: BufRead>(reader: &mut R) -> Result<i32> {
        let mut tree_locations = vec![];
        for line in reader.lines() {
            let line = line?;
            if line.is_empty() {
                break;
            }

            let mut trees_in_row = HashSet::new();
            for (i, c) in line.bytes().enumerate() {
                if c != TREE {
                    continue;
                }

                trees_in_row.insert(i);
            }

            tree_locations.push(trees_in_row);
        }

        let mut result = 0;
        for (row_i, trees_in_row) in tree_locations.iter().enumerate() {
            for start_i in trees_in_row {
                for end_i in trees_in_row {
                    if end_i <= start_i {
                        continue;
                    }

                    let distance = end_i - start_i;
                    let target_row = row_i + distance;
                    if target_row < tree_locations.len()
                        && tree_locations[target_row].contains(&start_i)
                        && tree_locations[target_row].contains(&end_i)
                    {
                        result += 1;
                    }
                }
            }
        }

        Ok(result)
    }

    fn part_2<R: BufRead>(reader: &mut R) -> Result<i32> {
        let mut row_length = 0;
        let mut has_tree = Vec::new();
        let mut tree_locations = Vec::new();
        for (row_i, line) in reader.lines().enumerate() {
            let line = line?;
            if line.is_empty() {
                break;
            }

            if row_length == 0 {
                row_length = line.len();
            } else {
                assert!(
                    row_length == line.len(),
                    "Input has inconsistent line lengths. Expected: {}, got: {}",
                    row_length,
                    line.len()
                );
            }

            has_tree.extend(line.bytes().map(|c| c == TREE));
            tree_locations.extend(
                line.bytes()
                    .enumerate()
                    .filter(|(_, c)| *c == TREE)
                    .map(|(col_i, _)| (row_i as isize, col_i as isize)),
            );
        }

        let mut result = 0;
        tree_locations.reverse();
        while let Some((row_i, col_i)) = tree_locations.pop() {
            has_tree[flatten_index(row_i, col_i, row_length)] = false;

            for &(row_j, col_j) in &tree_locations {
                let d_row = row_j - row_i;
                let d_col = col_j - col_i;

                let check_row = row_i + d_col;
                let check_col = col_i - d_row;
                if check_row < 0 || check_col < 0 || check_col >= row_length as isize {
                    continue;
                }
                let point_to_check = flatten_index(check_row, check_col, row_length);
                if point_to_check >= has_tree.len() || !has_tree[point_to_check] {
                    continue;
                }

                let check_row = row_j + d_col;
                let check_col = col_j - d_row;
                if check_row < 0 || check_col < 0 || check_col >= row_length as isize {
                    continue;
                }
                let point_to_check = flatten_index(check_row, check_col, row_length);
                if point_to_check >= has_tree.len() || !has_tree[point_to_check] {
                    continue;
                }

                result += 1
            }
        }

        Ok(result)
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
            #...#
            .....
            .....
            .....
            #...#
        "),
        1
    )]
    #[case(
        dedent!("
            #####
            #####
            #####
            #####
            #####
        "),
        30,
    )]
    fn test_part_1(#[case] input: &str, #[case] expected: i32) {
        let mut reader = io::Cursor::new(input);

        let result = Solver::part_1(&mut reader).expect("Solver should not fail.");
        assert_eq!(expected, result);
    }

    #[rstest]
    #[case(
        dedent!("
            #...#
            .....
            .....
            .....
            #...#
        "),
        1,
    )]
    #[case(
        dedent!("
            .#...
            ....#
            .....
            #....
            ...#.
        "),
        1,
    )]
    #[case(
        dedent!("
            ....#..
            .......
            #......
            .......
            ......#
            .......
            ..#....
        "),
        1,
    )]
    #[case(
        dedent!("
            #######
            #######
            #######
            #######
            #######
            #######
            #######
        "),
        196,
    )]
    fn test_part_2(#[case] input: &str, #[case] expected: i32) {
        let mut reader = io::Cursor::new(input);

        let result = Solver::part_2(&mut reader).expect("Solver should not fail.");
        assert_eq!(expected, result);
    }
}
