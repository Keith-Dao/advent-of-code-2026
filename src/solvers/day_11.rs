//! The day 11 solver.

use super::{InputFileError, InputFileResult, Result};
use std::io::{BufRead, Seek, SeekFrom};
use std::ops::{Add, Sub};

enum Value {
    Constant(i64),
    Accumulator,
}

impl Value {
    fn evaluate(&self, accumulator: i64) -> i64 {
        match self {
            Self::Constant(x) => *x,
            Self::Accumulator => accumulator,
        }
    }

    fn is_accumulator(&self) -> bool {
        match self {
            Self::Accumulator => true,
            _ => false,
        }
    }
}

impl TryFrom<&str> for Value {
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
    fn evaluate(&self, lhs: i64, rhs: i64) -> bool {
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

struct Operation {
    constant: i64,
    operator: Operator,
    is_accumulator_lhs: bool,
}

impl Operation {
    fn new(lhs: Value, operator: Operator, rhs: Value) -> Self {
        let is_accumulator_lhs = lhs.is_accumulator();
        Self {
            constant: (if is_accumulator_lhs { rhs } else { lhs }).evaluate(0),
            operator,
            is_accumulator_lhs,
        }
    }

    fn evaluate(&self, accumulator: i64) -> i64 {
        let (lhs, rhs) = if self.is_accumulator_lhs {
            (accumulator, self.constant)
        } else {
            (self.constant, accumulator)
        };

        self.operator.evaluate(lhs, rhs)
    }
}

struct Conditional {
    constant: i64,
    comparison: Comparison,
    is_accumulator_lhs: bool,
}

impl Conditional {
    fn new(lhs: Value, comparison: Comparison, rhs: Value) -> Self {
        let is_accumulator_lhs = lhs.is_accumulator();
        Self {
            constant: (if is_accumulator_lhs { rhs } else { lhs }).evaluate(0),
            comparison,
            is_accumulator_lhs,
        }
    }

    fn evaluate(&self, accumulator: i64) -> bool {
        let (lhs, rhs) = if self.is_accumulator_lhs {
            (accumulator, self.constant)
        } else {
            (self.constant, accumulator)
        };

        self.comparison.evaluate(lhs, rhs)
    }
}

struct Statement {
    operation: Operation,
    conditional: Option<Conditional>,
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

        let operation = Operation::new(
            tokens[0].try_into()?,
            tokens[1].try_into()?,
            tokens[2].try_into()?,
        );

        let conditional = if tokens.len() == 3 {
            None
        } else {
            Some(Conditional::new(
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

    fn at_value(value: i64) -> Self {
        Self {
            lower: value,
            upper: value,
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

    fn does_not_overlap(&self, other: Self) -> bool {
        self.upper + 1 < other.lower || other.upper + 1 < self.lower
    }

    fn overlaps(&self, other: Self) -> bool {
        !self.does_not_overlap(other)
    }

    fn union(mut self, mut other: Self) -> (Self, Option<Self>) {
        if self.overlaps(other) {
            self.lower = self.lower.min(other.lower);
            self.upper = self.upper.max(other.upper);
            return (self, None);
        }

        if self.lower > other.lower {
            std::mem::swap(&mut self, &mut other);
        }

        (self, Some(other))
    }

    fn is_valid(&self) -> bool {
        self.lower <= self.upper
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

            let apply = if let Some(conditional) = statement.conditional {
                conditional.evaluate(result)
            } else {
                true
            };

            if apply {
                result = statement.operation.evaluate(result);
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

        let mut intervals = vec![Interval::at_value(2026)];
        let mut prev_intervals_constrained = vec![];
        let mut new_intervals = vec![];
        for statement in statements.into_iter().rev() {
            new_intervals.clear();
            prev_intervals_constrained.clear();

            let new_candidate_constraint = if let Some(conditional) = statement.conditional {
                let old_candidate_constraint = match conditional {
                    Conditional {
                        constant: x,
                        comparison: Comparison::Greater,
                        is_accumulator_lhs: _,
                    } => Interval::new().with_upper(x),
                    Conditional {
                        constant: x,
                        comparison: Comparison::Lesser,
                        is_accumulator_lhs: _,
                    } => Interval::new().with_lower(x),
                };

                prev_intervals_constrained.extend(
                    intervals
                        .iter()
                        .map(|&interval| interval.merge(old_candidate_constraint))
                        .filter(|interval| interval.is_valid()),
                );

                match conditional {
                    Conditional {
                        constant: x,
                        comparison: Comparison::Greater,
                        is_accumulator_lhs: _,
                    } => Interval::new().with_lower(x + 1),

                    Conditional {
                        constant: x,
                        comparison: Comparison::Lesser,
                        is_accumulator_lhs: _,
                    } => Interval::new().with_upper(x - 1),
                }
            } else {
                Interval::new()
            };

            match statement.operation {
                Operation {
                    constant: x,
                    operator: Operator::Add,
                    is_accumulator_lhs: _,
                } => {
                    let constraint = Interval::at_value(x);
                    new_intervals.extend(
                        intervals
                            .iter()
                            .map(|&interval| {
                                (interval - constraint).merge(new_candidate_constraint)
                            })
                            .filter(|interval| interval.is_valid()),
                    );
                }
                Operation {
                    constant: x,
                    operator: Operator::Sub,
                    is_accumulator_lhs: true,
                } => {
                    let constraint = Interval::at_value(x);
                    new_intervals.extend(
                        intervals
                            .iter()
                            .map(|&interval| {
                                (interval + constraint).merge(new_candidate_constraint)
                            })
                            .filter(|interval| interval.is_valid()),
                    );
                }
                Operation {
                    constant: x,
                    operator: Operator::Sub,
                    is_accumulator_lhs: false,
                } => {
                    let constraint = Interval::at_value(x);
                    new_intervals.extend(
                        intervals
                            .iter()
                            .map(|&interval| {
                                (constraint - interval).merge(new_candidate_constraint)
                            })
                            .filter(|interval| interval.is_valid())
                            .rev(),
                    );
                }
            };

            let mut i = 0;
            let mut j = 0;

            intervals.clear();
            if prev_intervals_constrained.is_empty()
                || (!new_intervals.is_empty()
                    && new_intervals[i].upper <= prev_intervals_constrained[j].upper)
            {
                intervals.push(new_intervals[i]);
                i += 1;
            } else {
                intervals.push(prev_intervals_constrained[j]);
                j += 1;
            }

            let mut insert_new_interval = |interval| {
                if let Some(last_interval) = intervals.last_mut() {
                    let (new_last_interval, new_interval) = last_interval.union(interval);
                    *last_interval = new_last_interval;

                    if let Some(new_interval) = new_interval {
                        intervals.push(new_interval);
                    }
                }
            };

            while i < new_intervals.len() && j < prev_intervals_constrained.len() {
                let interval = if new_intervals[i].upper <= prev_intervals_constrained[j].upper {
                    i += 1;
                    new_intervals[i - 1]
                } else {
                    j += 1;
                    prev_intervals_constrained[j - 1]
                };

                insert_new_interval(interval);
            }

            while i < new_intervals.len() {
                insert_new_interval(new_intervals[i]);
                i += 1;
            }

            while j < prev_intervals_constrained.len() {
                insert_new_interval(prev_intervals_constrained[j]);
                j += 1;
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
