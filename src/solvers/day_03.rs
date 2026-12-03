//! The day 3 solver.

use super::Result;
use std::collections::HashSet;
use std::io::BufRead;

const TREE: char = '#';

/// Convert a 2d index into its flattened index.
const fn flatten_index(i: usize, j: usize, row_length: usize) -> usize {
    i * row_length + j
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
            for (i, c) in line.chars().enumerate() {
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
        let mut has_tree = Vec::new();
        let mut row_length = 0;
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

            has_tree.extend(line.chars().map(|c| c == TREE));
            tree_locations.extend(
                line.chars()
                    .enumerate()
                    .filter(|(_, c)| *c == TREE)
                    .map(|(col_i, _)| (row_i, col_i)),
            );
        }

        let mut result = 0;
        tree_locations.reverse();
        while let Some((row_i, col_i)) = tree_locations.pop() {
            for &(row_j, col_j) in &tree_locations {
                let d_row = row_j
                    .checked_signed_diff(row_i)
                    .expect("Row difference fits in isize range.");
                let d_col = col_j
                    .checked_signed_diff(col_i)
                    .expect("Column difference fits in isize range.");

                let point_to_check = match (
                    row_i.checked_add_signed(d_col),
                    col_i.checked_sub_signed(d_row),
                ) {
                    (Some(i), Some(j)) => flatten_index(i, j, row_length),
                    _ => continue,
                };
                if point_to_check >= has_tree.len() || !has_tree[point_to_check] {
                    continue;
                }

                let point_to_check = match (
                    row_j.checked_add_signed(d_col),
                    col_j.checked_sub_signed(d_row),
                ) {
                    (Some(i), Some(j)) => flatten_index(i, j, row_length),
                    _ => continue,
                };
                if point_to_check >= has_tree.len() || !has_tree[point_to_check] {
                    continue;
                }

                result += 1
            }
        }

        Ok(result / 2)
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
