//! The day 3 solver.

use super::Result;
use std::collections::HashSet;
use std::io::BufRead;

const TREE: char = '#';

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
        let mut tree_locations = HashSet::new();
        for (row_i, line) in reader.lines().enumerate() {
            let line = line?;
            if line.is_empty() {
                break;
            }

            for (col_i, c) in line.chars().enumerate() {
                if c != TREE {
                    continue;
                }

                tree_locations.insert((row_i as i32, col_i as i32));
            }
        }

        let mut result = 0;
        for (tl_i, tl_j) in tree_locations.iter() {
            for (tr_i, tr_j) in tree_locations.iter() {
                if tl_i == tr_i && tl_j == tr_j {
                    continue;
                }

                let d_i = tr_i - tl_i;
                let d_j = tr_j - tl_j;

                let bottom_left = (tl_i + d_j, tl_j - d_i);
                let bottom_right = (tr_i + d_j, tr_j - d_i);

                if tree_locations.contains(&bottom_left) && tree_locations.contains(&bottom_right) {
                    result += 1;
                }
            }
        }

        Ok(result / 4)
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
