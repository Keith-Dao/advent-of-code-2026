//! The day 11 solver.

use super::{InputFileError, InputFileResult, Result};
use std::io::{BufRead, Seek, SeekFrom};
use std::ops::{Add, Sub};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Interval {
    lower: i64,
    upper: i64,
}

impl Interval {
    fn new() -> Self {
        Self {
            lower: i64::MIN,
            upper: i64::MAX,
        }
    }

    fn with_lower(self, lower: i64) -> Self {
        Self {
            lower,
            upper: self.upper,
        }
    }

    fn with_upper(self, upper: i64) -> Self {
        Self {
            lower: self.lower,
            upper,
        }
    }

    fn merge(self, other: Self) -> Self {
        Self {
            lower: self.lower.max(other.lower),
            upper: self.upper.min(other.upper),
        }
    }

    fn does_not_overlap(&self, other: &Self) -> bool {
        self.upper + 1 < other.lower || other.upper + 1 < self.lower
    }

    fn overlaps(&self, other: &Self) -> bool {
        !self.does_not_overlap(other)
    }

    fn union(self, other: Self) -> Vec<Self> {
        if self.overlaps(&other) {
            vec![Self {
                lower: self.lower.min(other.lower),
                upper: self.upper.max(other.upper),
            }]
        } else {
            if self.lower < other.lower {
                vec![self, other]
            } else {
                vec![other, self]
            }
        }
    }
}

impl Add for Interval {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            lower: self.lower.saturating_add(rhs.lower),
            upper: self.upper.saturating_add(rhs.upper),
        }
    }
}

impl Sub for Interval {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            lower: self.lower.saturating_sub(rhs.upper),
            upper: self.upper.saturating_sub(rhs.lower),
        }
    }
}

/// Day 11 solver.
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
        11
    }

    fn part_1(&mut self) -> Result<String> {
        let mut result: i64 = 2026;
        for line in self.reader.by_ref().lines() {
            let line = line.map_err(InputFileError::from)?;
            if line.is_empty() {
                continue;
            }

            let tokens = line
                .split_once('=')
                .unwrap()
                .1
                .split_whitespace()
                .collect::<Vec<_>>();

            let x = if tokens[0] == "acc" {
                result
            } else {
                tokens[0].parse::<i64>().map_err(InputFileError::from)?
            };

            let y = if tokens[2] == "acc" {
                result
            } else {
                tokens[2].parse::<i64>().map_err(InputFileError::from)?
            };

            let apply = if tokens.len() == 3 {
                true
            } else {
                let x = if tokens[4] == "acc" {
                    result
                } else {
                    tokens[4].parse::<i64>().map_err(InputFileError::from)?
                };

                let y = if tokens[6] == "acc" {
                    result
                } else {
                    tokens[6].parse::<i64>().map_err(InputFileError::from)?
                };

                if tokens[5] == "<" { x < y } else { x > y }
            };

            if apply {
                result = if tokens[1] == "-" { x - y } else { x + y };
            };
        }

        Ok(result.to_string())
    }

    fn part_2(&mut self) -> Result<String> {
        let mut lines = vec![];

        for line in self.reader.by_ref().lines() {
            let line = line.map_err(InputFileError::from)?;
            if line.is_empty() {
                continue;
            }

            lines.push(line);
        }

        let mut intervals = vec![Interval::new().with_lower(2026).with_upper(2026)];
        let mut count = 0;
        for line in lines.into_iter().rev() {
            let tokens = line
                .split_once('=')
                .unwrap()
                .1
                .split_whitespace()
                .collect::<Vec<_>>();

            let mut new_intervals = vec![];

            match tokens[..=2] {
                ["acc", "+", x] | [x, "+", "acc"] => {
                    let x = x.parse::<i64>().map_err(InputFileError::from)?;
                    let constraint = Interval { lower: x, upper: x };
                    for &interval in &intervals {
                        new_intervals.push(interval - constraint);
                    }
                }
                ["acc", "-", x] => {
                    let x = x.parse::<i64>().map_err(InputFileError::from)?;
                    let constraint = Interval { lower: x, upper: x };
                    for &interval in &intervals {
                        new_intervals.push(interval + constraint);
                    }
                }
                [x, "-", "acc"] => {
                    let x = x.parse::<i64>().map_err(InputFileError::from)?;
                    let constraint = Interval { lower: x, upper: x };
                    for &interval in &intervals {
                        new_intervals.push(constraint - interval);
                    }
                }
                _ => panic!("Invalid state"),
            }

            if tokens.len() > 3 {
                let new_candidate_constraint = match (tokens[5], tokens[6]) {
                    (">", x) => {
                        let x = x.parse::<i64>().map_err(InputFileError::from)?;
                        Interval::new().with_lower(x + 1)
                    }
                    ("<", x) => {
                        let x = x.parse::<i64>().map_err(InputFileError::from)?;
                        Interval::new().with_upper(x - 1)
                    }
                    _ => panic!("Invalid state"),
                };

                for interval in new_intervals.iter_mut() {
                    *interval = (*interval).merge(new_candidate_constraint);
                }

                let old_candidate_constraint = match (tokens[5], tokens[6]) {
                    (">", x) => {
                        let x = x.parse::<i64>().map_err(InputFileError::from)?;
                        Interval::new().with_upper(x)
                    }
                    ("<", x) => {
                        let x = x.parse::<i64>().map_err(InputFileError::from)?;
                        Interval::new().with_lower(x)
                    }
                    _ => panic!("Invalid state"),
                };

                for &interval in &intervals {
                    new_intervals.push(interval.merge(old_candidate_constraint));
                }
            }

            new_intervals = new_intervals
                .into_iter()
                .filter(|interval| interval.lower <= interval.upper)
                .collect();

            new_intervals.sort_by_key(|interval| (interval.upper, interval.lower));

            let mut new_intervals = new_intervals.into_iter();
            intervals.clear();

            intervals.push(new_intervals.next().unwrap());
            for interval in new_intervals {
                let current_interval = intervals.pop().unwrap();
                intervals.extend(current_interval.union(interval));
            }
        }

        Ok(intervals
            .into_iter()
            .map(|interval| interval.upper - interval.lower + 1)
            .sum::<i64>()
            .to_string())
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
            acc = acc + 48 if acc < 460
            acc = 1538 - acc
            acc = 2109 - acc if acc > 1055
            acc = acc + 513
            acc = acc + -8 if acc > 1554
            acc = 3937 - acc
            acc = 4773 - acc if acc > 2385
            acc = acc + 1 if acc > 2380
            acc = 4765 - acc if acc < 2382
            acc = acc + -1 if acc < 2384
            acc = 4769 - acc if acc < 2385
            acc = acc + -359
        "),
        "3545"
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
            acc = acc + 48 if acc < 460
            acc = 1538 - acc
            acc = 2109 - acc if acc > 1055
            acc = acc + 513
            acc = acc + -8 if acc > 1554
            acc = 3937 - acc
            acc = 4773 - acc if acc > 2385
            acc = acc + 1 if acc > 2380
            acc = 4765 - acc if acc < 2382
            acc = acc + -1 if acc < 2384
            acc = 4769 - acc if acc < 2385
            acc = acc + -359
        "),
        "40",
    )]
    fn test_part_2(#[case] input: &str, #[case] expected: &str) {
        let reader = io::Cursor::new(input);
        let mut solver = Solver::new(reader);

        let result = solver.part_2().expect("Solver should not fail.");

        assert_eq!(expected, result);
    }
}
