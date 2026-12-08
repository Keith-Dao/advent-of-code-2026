//! The day 3 solver.

use super::{InputFileResult, Result};
use std::io::{BufRead, Seek, SeekFrom};

/// The tree character in the input.
const TREE: u8 = b'#';

/// A struct containing the tree locations.
struct Trees {
    contains: Vec<bool>,
    locations: Vec<(isize, isize)>,
    row_length: usize,
}

impl Trees {
    /// Create a new empty trees struct.
    fn new() -> Self {
        Self {
            contains: Vec::new(),
            locations: Vec::new(),
            row_length: 0,
        }
    }
}

/// Extract the tree locations into a set and the get the input's row length.
///
/// Errors:
///
/// IO errors from line reads.
fn extract_trees<R: BufRead>(reader: &mut R) -> InputFileResult<Trees> {
    let mut trees = Trees::new();
    for (row, line) in reader.lines().enumerate() {
        let line = line?;
        if line.is_empty() {
            break;
        }

        if trees.row_length == 0 {
            trees.row_length = line.len();
        } else {
            assert!(
                trees.row_length == line.len(),
                "Input has inconsistent line lengths. Expected: {}, got: {}",
                trees.row_length,
                line.len()
            );
        }

        trees.contains.extend(line.bytes().map(|c| c == TREE));
        trees.locations.extend(
            line.bytes()
                .enumerate()
                .filter(|(_, c)| *c == TREE)
                .map(|(col, _)| (row as isize, col as isize)),
        );
    }

    // Allow for constant time pop removal while keeping ascending traversal.
    trees.locations.reverse();

    Ok(trees)
}

/// Convert a 2d index into its flattened index.
const fn flatten_index(row: isize, col: isize, row_length: usize) -> usize {
    row as usize * row_length + col as usize
}

/// Day 3 solver.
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
        3
    }

    fn part_1(&mut self) -> Result<String> {
        let mut trees = extract_trees(&mut self.reader)?;

        let mut result = 0;
        while let Some((a_row, a_col)) = trees.locations.pop() {
            for &(b_row, b_col) in trees.locations.iter().rev() {
                if a_row != b_row {
                    break;
                }

                let distance = b_col - a_col;
                let target_row = a_row + distance;

                if target_row as usize * trees.row_length >= trees.contains.len()
                    || !trees.contains[flatten_index(target_row, a_col, trees.row_length)]
                    || !trees.contains[flatten_index(target_row, b_col, trees.row_length)]
                {
                    continue;
                }

                result += 1;
            }
        }

        Ok(result.to_string())
    }

    fn part_2(&mut self) -> Result<String> {
        let mut trees = extract_trees(&mut self.reader)?;

        let mut result = 0;
        while let Some((a_row, a_col)) = trees.locations.pop() {
            trees.contains[flatten_index(a_row, a_col, trees.row_length)] = false;

            for &(b_row, b_col) in &trees.locations {
                let row_change = b_row - a_row;
                let col_change = b_col - a_col;

                if [(a_row, a_col), (b_row, b_col)]
                    .into_iter()
                    .any(|(source_row, source_col)| {
                        let row = source_row + col_change;
                        let col = source_col - row_change;
                        row < 0
                            || col < 0
                            || col as usize >= trees.row_length
                            || row as usize * trees.row_length >= trees.contains.len()
                            || !trees.contains[flatten_index(row, col, trees.row_length)]
                    })
                {
                    continue;
                }

                result += 1
            }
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
            #...#
            .....
            .....
            .....
            #...#
        "),
        "1"
    )]
    #[case(
        dedent!("
            #####
            #####
            #####
            #####
            #####
        "),
        "30",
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
            #...#
            .....
            .....
            .....
            #...#
        "),
        "1",
    )]
    #[case(
        dedent!("
            .#...
            ....#
            .....
            #....
            ...#.
        "),
        "1",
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
        "1",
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
        "196",
    )]
    fn test_part_2(#[case] input: &str, #[case] expected: &str) {
        let reader = io::Cursor::new(input);
        let mut solver = Solver::new(reader);

        let result = solver.part_2().expect("Solver should not fail.");

        assert_eq!(expected, result);
    }
}
