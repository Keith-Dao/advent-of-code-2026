//! The day 11 solver.

use super::{InputFileError, InputFileResult, Result};
use interval::Interval;
use parser::{Comparison, Conditional, Operation, Operator, Statement};
use std::io::{BufRead, Seek, SeekFrom};

/// This module contains the parser elements.
mod parser {
    use super::{InputFileError, InputFileResult};

    /// The values in a statement.
    pub(super) enum Value {
        /// A constant value.
        Constant(i64),
        /// The accumulator value.
        Accumulator,
    }

    impl Value {
        /// Evaluates the value to its numeric value.
        pub(super) fn evaluate(&self, accumulator_value: i64) -> i64 {
            match self {
                Self::Constant(x) => *x,
                Self::Accumulator => accumulator_value,
            }
        }

        /// Checks if the value is an accumulator.
        pub(super) fn is_accumulator(&self) -> bool {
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

    /// The possible operations in a statement.
    pub(super) enum Operator {
        /// The addition operator.
        Add,
        /// The subtraction operator.
        Sub,
    }

    impl Operator {
        /// Evaluates the operation given the left and right hand side values.
        pub(super) fn evaluate(&self, lhs: i64, rhs: i64) -> i64 {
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

    /// The comparison operators in a condition.
    pub(super) enum Comparison {
        /// The greater than comparison operator.
        Greater,
        /// The lesser than comparison operator.
        Lesser,
    }

    impl Comparison {
        /// Evaluates the comparison operator given the left and right hand side.
        pub(super) fn evaluate(&self, lhs: i64, rhs: i64) -> bool {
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

    /// The operation for a statement.
    ///
    /// Assumptions:
    ///
    /// An operation contains exactly one constant and one accumulator, which gets assigned to the
    /// accumulator.
    pub(super) struct Operation {
        /// The constant value.
        pub(super) constant: i64,
        /// The operation to perform.
        pub(super) operator: Operator,
        /// Whether the accumulator is on the left hand side of the operator.
        pub(super) is_accumulator_lhs: bool,
    }

    impl Operation {
        /// Create a new operation given the operation elements.
        pub(super) fn new(lhs: Value, operator: Operator, rhs: Value) -> Self {
            let is_accumulator_lhs = lhs.is_accumulator();
            Self {
                constant: (if is_accumulator_lhs { rhs } else { lhs }).evaluate(0),
                operator,
                is_accumulator_lhs,
            }
        }

        /// Evaluates the operation.
        pub(super) fn evaluate(&self, accumulator: i64) -> i64 {
            let (lhs, rhs) = if self.is_accumulator_lhs {
                (accumulator, self.constant)
            } else {
                (self.constant, accumulator)
            };

            self.operator.evaluate(lhs, rhs)
        }
    }

    /// The conditional component of a statement.
    ///
    /// Assumptions:
    ///
    /// It is assumed that the conditional component has exactly one accumulator and constant, where
    /// the accumulator is always on the left hand side of the comparison operator.
    pub(super) struct Conditional {
        /// The constant comparison value.
        pub(super) constant: i64,
        /// The comparison operation.
        pub(super) comparison: Comparison,
    }

    impl Conditional {
        /// Create a new conditional component with the operator and constant.
        pub(super) fn new(comparison: Comparison, constant: Value) -> Self {
            Self {
                constant: constant.evaluate(0),
                comparison,
            }
        }

        /// Evaluate the comparison.
        pub(super) fn evaluate(&self, accumulator: i64) -> bool {
            self.comparison.evaluate(accumulator, self.constant)
        }
    }

    /// An input statement.
    pub(super) struct Statement {
        /// The operation to apply in the statement.
        pub(super) operation: Operation,
        /// The optional conditional statement to determine whether to apply the operation.
        pub(super) conditional: Option<Conditional>,
    }

    impl TryFrom<&str> for Statement {
        type Error = InputFileError;

        fn try_from(value: &str) -> InputFileResult<Self> {
            // Statements should be in the form: "acc = x + y if acc > z"
            // This will give the tokens: ["x", "+", "y", "if", "acc", ">", "z"]
            let tokens = value
                .split_once('=')
                .ok_or(InputFileError::InvalidInput(
                    "\"=\" is missing from one of the input lines.".to_string(),
                ))?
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
}

/// The module with the interval.
mod interval {
    use std::ops::{Add, Sub};

    /// An interval containing all the elements from lower to upper inclusive.
    #[derive(Clone, Copy, Debug)]
    pub(super) struct Interval {
        pub(super) lower: i64,
        pub(super) upper: i64,
    }

    impl Interval {
        /// Create the default interval with all possible i64 values.
        pub(super) fn default() -> Self {
            Self {
                lower: i64::MIN,
                upper: i64::MAX,
            }
        }

        /// Create an interval spanning one value.
        pub(super) fn from_value(value: i64) -> Self {
            Self {
                lower: value,
                upper: value,
            }
        }

        /// Create a copied interval with the new lower limit.
        pub(super) fn with_lower(self, lower: i64) -> Self {
            Self {
                lower,
                upper: self.upper,
            }
        }

        /// Create a copied interval with the new upper limit.
        pub(super) fn with_upper(self, upper: i64) -> Self {
            Self {
                lower: self.lower,
                upper,
            }
        }

        /// Create the merged intersection of this interval with another interval.
        ///
        /// Note:
        ///
        /// This can create invalid intervals. Use [`is_valid`] to validate the result.
        pub(super) fn merge_unchecked(self, other: Self) -> Self {
            Self {
                lower: self.lower.max(other.lower),
                upper: self.upper.min(other.upper),
            }
        }

        /// Checks if this interval is disjoint from another interval.
        pub(super) fn is_disjoint(&self, other: Self) -> bool {
            self.upper + 1 < other.lower || other.upper + 1 < self.lower
        }

        /// Checks if this interval overlaps with another interval.
        pub(super) fn overlaps(&self, other: Self) -> bool {
            !self.is_disjoint(other)
        }

        /// Create the union of this interval with another interval.
        ///
        /// Note:
        ///
        /// This function does not check if the intervals are actually overlapping and can introduce
        /// an invalid range if the intervals were not overlapping. Use [`overlaps`] to check before
        /// usage if overlap is not guaranteed.
        pub(super) fn union_overlapping_unchecked(mut self, other: Self) -> Self {
            self.lower = self.lower.min(other.lower);
            self.upper = self.upper.max(other.upper);
            self
        }

        /// Checks if this interval is a valid interval.
        pub(super) fn is_valid(&self) -> bool {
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

            let should_apply = if let Some(conditional) = statement.conditional {
                conditional.evaluate(result)
            } else {
                true
            };

            if should_apply {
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

        let mut prev_intervals_to_add = Vec::with_capacity(10_000);
        let mut new_intervals_to_add = Vec::with_capacity(20_000);
        let mut intervals =
            Vec::with_capacity(prev_intervals_to_add.capacity() + new_intervals_to_add.capacity());
        intervals.push(Interval::from_value(2026));
        for statement in statements.into_iter().rev() {
            new_intervals_to_add.clear();
            prev_intervals_to_add.clear();

            let new_interval_constraint = if let Some(conditional) = statement.conditional {
                let (prev_interval_constraint, new_interval_constraint) = match conditional {
                    Conditional {
                        constant: x,
                        comparison: Comparison::Greater,
                    } => (
                        Interval::default().with_upper(x),
                        Interval::default().with_lower(x + 1),
                    ),
                    Conditional {
                        constant: x,
                        comparison: Comparison::Lesser,
                    } => (
                        Interval::default().with_lower(x),
                        Interval::default().with_upper(x - 1),
                    ),
                };

                prev_intervals_to_add.extend(
                    intervals
                        .iter()
                        .map(|&interval| interval.merge_unchecked(prev_interval_constraint))
                        .filter(|interval| interval.is_valid()),
                );

                new_interval_constraint
            } else {
                Interval::default()
            };

            match statement.operation {
                Operation {
                    constant: x,
                    operator: Operator::Add,
                    is_accumulator_lhs: _,
                } => {
                    let constraint = Interval::from_value(x);
                    new_intervals_to_add.extend(
                        intervals
                            .iter()
                            .map(|&interval| {
                                (interval - constraint).merge_unchecked(new_interval_constraint)
                            })
                            .filter(|interval| interval.is_valid()),
                    );
                }
                Operation {
                    constant: x,
                    operator: Operator::Sub,
                    is_accumulator_lhs: true,
                } => {
                    let constraint = Interval::from_value(x);
                    new_intervals_to_add.extend(
                        intervals
                            .iter()
                            .map(|&interval| {
                                (interval + constraint).merge_unchecked(new_interval_constraint)
                            })
                            .filter(|interval| interval.is_valid()),
                    );
                }
                Operation {
                    constant: x,
                    operator: Operator::Sub,
                    is_accumulator_lhs: false,
                } => {
                    let constraint = Interval::from_value(x);
                    new_intervals_to_add.extend(
                        intervals
                            .iter()
                            .map(|&interval| {
                                (constraint - interval).merge_unchecked(new_interval_constraint)
                            })
                            .filter(|interval| interval.is_valid())
                            .rev(),
                    );
                }
            };

            let mut i = 0;
            let mut j = 0;

            intervals.clear();
            while i < new_intervals_to_add.len() && j < prev_intervals_to_add.len() {
                let mut new_interval =
                    if new_intervals_to_add[i].upper <= prev_intervals_to_add[j].upper {
                        i += 1;
                        new_intervals_to_add[i - 1]
                    } else {
                        j += 1;
                        prev_intervals_to_add[j - 1]
                    };

                let mut merged = true;
                while merged {
                    merged = false;

                    while i < new_intervals_to_add.len()
                        && new_interval.overlaps(new_intervals_to_add[i])
                    {
                        new_interval =
                            new_interval.union_overlapping_unchecked(new_intervals_to_add[i]);
                        i += 1;
                        merged = true;
                    }

                    while j < prev_intervals_to_add.len()
                        && new_interval.overlaps(prev_intervals_to_add[j])
                    {
                        new_interval =
                            new_interval.union_overlapping_unchecked(prev_intervals_to_add[j]);
                        j += 1;
                        merged = true;
                    }
                }

                intervals.push(new_interval);
            }

            intervals.extend_from_slice(&new_intervals_to_add[i..]);
            intervals.extend_from_slice(&prev_intervals_to_add[j..]);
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
