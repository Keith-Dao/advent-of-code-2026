//! The day 11 solver.

use super::{InputFileError, InputFileResult, Result};
use std::io::{BufRead, Seek, SeekFrom};
use std::ops::{Add, Sub};

enum Variable {
    Constant(i64),
    Accumulator,
}

impl Variable {
    fn evaluate(&self, accumulator: i64) -> i64 {
        match self {
            Self::Constant(x) => *x,
            Self::Accumulator => accumulator,
        }
    }
}

impl TryFrom<&str> for Variable {
    type Error = InputFileError;
    fn try_from(value: &str) -> InputFileResult<Self> {
        match value {
            "acc" => Ok(Self::Accumulator),
            _ => Ok(Self::Constant(value.parse()?)),
        }
    }
}

enum Operator {
    Add,
    Sub,
}

impl Operator {
    fn evaluate(&self, lhs: i64, rhs: i64) -> i64 {
        match self {
            Self::Add => lhs + rhs,
            Self::Sub => lhs - rhs,
        }
    }
}

impl TryFrom<&str> for Operator {
    type Error = InputFileError;
    fn try_from(value: &str) -> InputFileResult<Self> {
        match value {
            "+" => Ok(Self::Add),
            "-" => Ok(Self::Sub),
            _ => Err(InputFileError::InvalidInput(
                "Invalid operator.".to_string(),
            )),
        }
    }
}

enum Comparison {
    Greater,
    Lesser,
}

impl Comparison {
    fn evalulate(&self, lhs: i64, rhs: i64) -> bool {
        match self {
            Self::Greater => lhs > rhs,
            Self::Lesser => lhs < rhs,
        }
    }
}

impl TryFrom<&str> for Comparison {
    type Error = InputFileError;
    fn try_from(value: &str) -> InputFileResult<Self> {
        match value {
            ">" => Ok(Self::Greater),
            "<" => Ok(Self::Lesser),
            _ => Err(InputFileError::InvalidInput(
                "Invalid operator.".to_string(),
            )),
        }
    }
}

struct Statement {
    operation: (Variable, Operator, Variable),
    conditional: Option<(Variable, Comparison, Variable)>,
}

impl TryFrom<&str> for Statement {
    type Error = InputFileError;

    fn try_from(value: &str) -> InputFileResult<Self> {
        let tokens = value
            .split_once('=')
            .unwrap()
            .1
            .split_whitespace()
            .collect::<Vec<_>>();

        let operation = (
            tokens[0].try_into()?,
            tokens[1].try_into()?,
            tokens[2].try_into()?,
        );

        let conditional = if tokens.len() == 3 {
            None
        } else {
            Some((
                tokens[4].try_into()?,
                tokens[5].try_into()?,
                tokens[6].try_into()?,
            ))
        };

        Ok(Self {
            operation,
            conditional,
        })
    }
}

impl TryFrom<String> for Statement {
    type Error = InputFileError;

    fn try_from(value: String) -> InputFileResult<Self> {
        Statement::try_from(value.as_str())
    }
}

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

            let statement = Statement::try_from(line)?;

            let x = statement.operation.0.evaluate(result);
            let y = statement.operation.2.evaluate(result);

            let apply = if let Some(conditional) = statement.conditional {
                let x = conditional.0.evaluate(result);
                let y = conditional.2.evaluate(result);
                conditional.1.evalulate(x, y)
            } else {
                true
            };

            if apply {
                result = statement.operation.1.evaluate(x, y);
            };
        }

        Ok(result.to_string())
    }

    fn part_2(&mut self) -> Result<String> {
        let mut statements = vec![];

        for line in self.reader.by_ref().lines() {
            let line = line.map_err(InputFileError::from)?;
            if line.is_empty() {
                continue;
            }

            statements.push(Statement::try_from(line)?);
        }

        let mut intervals = vec![Interval::new().with_lower(2026).with_upper(2026)];
        for statement in statements.into_iter().rev() {
            let mut new_intervals = vec![];

            match statement.operation {
                (Variable::Accumulator, Operator::Add, Variable::Constant(x))
                | (Variable::Constant(x), Operator::Add, Variable::Accumulator) => {
                    let constraint = Interval { lower: x, upper: x };
                    for &interval in &intervals {
                        new_intervals.push(interval - constraint);
                    }
                }
                (Variable::Accumulator, Operator::Sub, Variable::Constant(x)) => {
                    let constraint = Interval { lower: x, upper: x };
                    for &interval in &intervals {
                        new_intervals.push(interval + constraint);
                    }
                }
                (Variable::Constant(x), Operator::Sub, Variable::Accumulator) => {
                    let constraint = Interval { lower: x, upper: x };
                    for &interval in &intervals {
                        new_intervals.push(constraint - interval);
                    }
                }
                _ => panic!("Invalid state"),
            }

            if let Some(conditional) = statement.conditional {
                let new_candidate_constraint = match conditional {
                    (_, Comparison::Greater, Variable::Constant(x)) => {
                        Interval::new().with_lower(x + 1)
                    }
                    (_, Comparison::Lesser, Variable::Constant(x)) => {
                        Interval::new().with_upper(x - 1)
                    }
                    _ => panic!("Invalid state"),
                };

                for interval in new_intervals.iter_mut() {
                    *interval = (*interval).merge(new_candidate_constraint);
                }

                let old_candidate_constraint = match conditional {
                    (_, Comparison::Greater, Variable::Constant(x)) => {
                        Interval::new().with_upper(x)
                    }
                    (_, Comparison::Lesser, Variable::Constant(x)) => Interval::new().with_lower(x),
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
