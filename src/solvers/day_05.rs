//! The day 5 solver.

use super::{InputFileError, InputFileResult, Result};
use std::io::{BufRead, Seek, SeekFrom};
use std::mem;
use std::result;
use std::vec;

/// The starting display value.
const START_VALUE: i32 = 0;

/// The button options.
enum Button {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace(i32, i32),
    Octal,
    Backspace,
}

impl TryFrom<&str> for Button {
    type Error = InputFileError;

    /// Try convert a button string to its respective [`Button`].
    ///
    /// It is assumed that all number values are single digit.
    fn try_from(value: &str) -> InputFileResult<Self> {
        match value.as_bytes() {
            b"[oct]" => Ok(Self::Octal),
            b"[bksp]" => Ok(Self::Backspace),
            [b'[', b'*', x, b']'] if x.is_ascii_digit() => {
                let x = (x - b'0') as _;
                Ok(Self::Multiply(x))
            }
            [b'[', b'/', x, b']'] if x.is_ascii_digit() => {
                let x = (x - b'0') as _;
                Ok(Self::Divide(x))
            }
            [b'[', x, b'-', b'>', y, b']'] if x.is_ascii_digit() && y.is_ascii_digit() => {
                let x = (x - b'0') as _;
                let y = (y - b'0') as _;
                Ok(Self::Replace(x, y))
            }
            [b'[', x, b']'] if x.is_ascii_digit() => {
                let x = (x - b'0') as _;
                Ok(Self::Append(x))
            }
            _ => Err(format!("Unexpected button input: {}", value)
                .as_str()
                .into()),
        }
    }
}

/// Parses the buttons from the input.
///
/// Errors:
///
/// IO errors from line reads.
fn get_buttons<R: BufRead>(reader: &mut R) -> InputFileResult<Vec<Button>> {
    reader
        .lines()
        .map_while(result::Result::ok)
        .filter(|line| !line.is_empty())
        .flat_map(|line| {
            line.split_whitespace()
                .map(|button| button.try_into())
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Apply the button operation to the current value.
fn apply_button(button: &Button, current: i32) -> i32 {
    match *button {
        Button::Octal => {
            let mut mask = 1;
            let mut result = 0;
            let mut current = current;

            while current > 0 {
                result += mask * (current % 8);
                current /= 8;
                mask *= 10;
            }

            result
        }
        Button::Backspace => current / 10,
        Button::Multiply(x) => current * x,
        Button::Divide(x) => current / x,
        Button::Replace(initial, replacement) => {
            if current == initial {
                return replacement;
            }

            let mut mask = 1;
            let mut result = 0;
            let mut current = current;

            while current > 0 {
                let digit = current % 10;
                current /= 10;

                let digit = if digit == initial { replacement } else { digit };
                result += digit * mask;
                mask *= 10;
            }

            result
        }
        Button::Append(x) => current * 10 + x,
    }
}

/// A bit set.
struct BitSet<const N: usize> {
    /// Boolean array tracking whether a number has been inserted.
    is_set: [bool; N],

    /// The values that have been inserted.
    values: Vec<i32>,
}

impl<const N: usize> BitSet<N> {
    /// Creates a new bit set.
    fn new() -> Self {
        Self {
            is_set: [false; N],
            values: Vec::with_capacity(N),
        }
    }

    /// Inserts a value into the bit set and returns whether it had been inserted before.
    fn insert(&mut self, x: i32) -> bool {
        let is_new = !self.contains(&x);
        if is_new {
            self.values.push(x);
            self.is_set[x as usize] = true;
        }

        is_new
    }

    /// Checks if the value has been inserted.
    fn contains(&self, x: &i32) -> bool {
        self.is_set[*x as usize]
    }
}

impl<const N: usize> IntoIterator for BitSet<N> {
    type Item = i32;
    type IntoIter = vec::IntoIter<Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.values.into_iter()
    }
}

/// Day 5 solver.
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
        5
    }

    fn part_1(&mut self) -> Result<String> {
        let buttons = get_buttons(&mut self.reader)?;

        const MAX_VALUE: usize = 1_000;
        let mut seen = BitSet::<MAX_VALUE>::new();
        let mut stack = Vec::with_capacity(MAX_VALUE);
        let mut next_stack = Vec::with_capacity(MAX_VALUE);

        seen.insert(START_VALUE);
        stack.push(START_VALUE);

        const MAX_BUTTON_PRESSES: usize = 3;
        for _ in 0..MAX_BUTTON_PRESSES {
            while let Some(x) = stack.pop() {
                for button in &buttons {
                    let next = apply_button(button, x);

                    if seen.insert(next) {
                        next_stack.push(next);
                    }
                }
            }

            mem::swap(&mut stack, &mut next_stack);
        }

        Ok(seen.into_iter().sum::<i32>().to_string())
    }

    fn part_2(&mut self) -> Result<String> {
        let buttons = get_buttons(&mut self.reader)?;

        const MAX_VALUE: usize = 10_000;
        let mut seen = BitSet::<MAX_VALUE>::new();
        let mut stack = Vec::with_capacity(MAX_VALUE);
        let mut next_stack = Vec::with_capacity(MAX_VALUE);

        seen.insert(START_VALUE);
        stack.push(START_VALUE);

        while !stack.is_empty() {
            while let Some(x) = stack.pop() {
                for button in &buttons {
                    let next = apply_button(button, x);

                    if next >= MAX_VALUE as _ {
                        continue;
                    }

                    if seen.insert(next) {
                        next_stack.push(next);
                    }
                }
            }

            mem::swap(&mut stack, &mut next_stack);
        }

        Ok(seen.into_iter().sum::<i32>().to_string())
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
            [9] [*9] [/2] [1->9] [oct] [bksp]
        "),
        "4268"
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
            [9] [*9] [/2] [1->9] [oct] [bksp]
        "),
        "35332647",
    )]
    fn test_part_2(#[case] input: &str, #[case] expected: &str) {
        let reader = io::Cursor::new(input);
        let mut solver = Solver::new(reader);

        let result = solver.part_2().expect("Solver should not fail.");

        assert_eq!(expected, result);
    }
}
