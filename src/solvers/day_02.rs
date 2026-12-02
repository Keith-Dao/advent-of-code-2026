//! The day 2 solver.

use super::Result;
use std::collections::HashMap;
use std::io::BufRead;

/// Day 2 solver.
pub struct Solver;

const PATTERN: &str = "roygbv";

impl super::Solver for Solver {
    fn day() -> u8 {
        2
    }

    fn part_1<R: BufRead>(reader: &mut R) -> Result<i32> {
        let mut result = 0;
        let mapping = PATTERN
            .chars()
            .enumerate()
            .map(|(i, c)| (c, i))
            .collect::<HashMap<_, _>>();
        let mut current = 0;
        for line in reader.lines() {
            let line = line?;
            if line.is_empty() {
                continue;
            }

            for c in line.chars() {
                let target = *mapping.get(&c).unwrap();
                let distance = if target <= current {
                    target + PATTERN.len() - current
                } else {
                    target - current
                };

                result += distance;
                current = target;
            }
        }

        Ok(result as _)
    }

    fn part_2<R: BufRead>(reader: &mut R) -> Result<i32> {
        let mapping = PATTERN
            .chars()
            .enumerate()
            .map(|(i, c)| (c, i))
            .collect::<HashMap<_, _>>();
        let mut counts = [0; 6];
        let mut result = 0;
        for line in reader.lines() {
            let line = line?;
            if line.is_empty() {
                continue;
            }

            for c in line.chars() {
                counts[*mapping.get(&c).unwrap()] += 1;
            }

            let order = [0, 5, 4, 3, 2, 1];
            let mut current = 0;

            for i in order {
                if counts[i] == 0 {
                    continue;
                }

                let target = i;
                let distance = if target <= current {
                    target + PATTERN.len() - current
                } else {
                    target - current
                };
                result += distance;
                result += (counts[i] - 1) * 6;
                current = target;
            }
        }

        Ok(result as _)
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
            obbvb
            "),
        16
    )]
    #[case(
        dedent!("
            roygbv
            "),
        11
    )]
    fn test_part_1(#[case] input: &str, #[case] expected: i32) {
        let mut reader = io::Cursor::new(input);

        let result = Solver::part_1(&mut reader).expect("Solver should not fail.");
        assert_eq!(expected, result);
    }

    #[rstest]
    #[case(
        dedent!("
            rybryb
            "),
        32
    )]
    fn test_part_2(#[case] input: &str, #[case] expected: i32) {
        let mut reader = io::Cursor::new(input);

        let result = Solver::part_2(&mut reader).expect("Solver should not fail.");
        assert_eq!(expected, result);
    }
}
