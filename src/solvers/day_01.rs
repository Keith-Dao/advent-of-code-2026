//! The day 1 solver.

use super::Result;
use std::collections::HashMap;
use std::io::BufRead;

/// Day 1 solver.
pub struct Solver;

impl super::Solver for Solver {
    fn day() -> u8 {
        1
    }

    fn part_1<R: BufRead>(reader: &mut R) -> Result<i32> {
        let mut counter = HashMap::<i32, i32>::new();
        for line in reader.lines() {
            let line = line?;
            if line == "" {
                break;
            }

            let x = line.parse::<i32>().expect("Input lines are all numbers.");
            *counter.entry(x).or_default() += 1;
        }

        let mut top_0 = counter
            .iter()
            .min_by_key(|(_, count)| **count)
            .map(|(&x, &y)| (x, y))
            .expect("Counter has at least 3 unique values.");
        let mut top_1 = top_0;
        let mut top_2 = top_0;

        for (x, count) in counter {
            if count > top_0.1 {
                top_2 = top_1;
                top_1 = top_0;
                top_0 = (x, count);
            } else if count > top_1.1 {
                top_2 = top_1;
                top_1 = (x, count);
            } else if count > top_2.1 {
                top_2 = (x, count);
            }
        }

        Ok(top_0.0 * top_1.0 * top_2.0)
    }

    fn part_2<R: BufRead>(reader: &mut R) -> Result<i32> {
        let mut counter = HashMap::<i32, i32>::new();
        for line in reader.lines() {
            let line = line?;
            if line == "" {
                break;
            }

            let x = line.parse::<i32>().expect("Input lines are all numbers.");
            *counter.entry(x).or_default() += 1;
        }

        let mut bottom_0 = counter
            .iter()
            .max_by_key(|(_, count)| **count)
            .map(|(&x, &y)| (x, y))
            .expect("Counter has at least 3 unique values.");
        let mut bottom_1 = bottom_0;
        let mut bottom_2 = bottom_0;

        for (x, count) in counter {
            if count < bottom_0.1 {
                bottom_2 = bottom_1;
                bottom_1 = bottom_0;
                bottom_0 = (x, count);
            } else if count < bottom_1.1 {
                bottom_2 = bottom_1;
                bottom_1 = (x, count);
            } else if count < bottom_2.1 {
                bottom_2 = (x, count);
            }
        }

        Ok(bottom_0.0 * bottom_1.0 * bottom_2.0)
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
            57
            57
            55
            57
            76
            78
            57
            45
            43
            78
            43
            76
            43
            78
            57
            45
            57
            76
            43
            43
            76
        "),
        186276
    )]
    fn test_part_1(#[case] input: &str, #[case] expected: i32) {
        let mut reader = io::Cursor::new(input);

        let result = Solver::part_1(&mut reader).expect("Solver should not fail.");
        assert_eq!(expected, result);
    }

    #[rstest]
    #[case(
        dedent!("
            57
            57
            55
            57
            76
            78
            57
            45
            43
            78
            43
            76
            43
            78
            57
            45
            57
            76
            43
            43
            76
        "),
        193050
    )]
    fn test_part_2(#[case] input: &str, #[case] expected: i32) {
        let mut reader = io::Cursor::new(input);

        let result = Solver::part_2(&mut reader).expect("Solver should not fail.");
        assert_eq!(expected, result);
    }
}
