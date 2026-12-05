//! The day 5 solver.

use super::{InputFileError, InputFileResult, Result};
use std::io::BufRead;
use std::result;
use std::vec;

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
            [b'[', b'*', x, b']'] => {
                assert!(x.is_ascii_digit());
                let x = (x - b'0') as _;
                Ok(Self::Multiply(x))
            }
            [b'[', b'/', x, b']'] => {
                assert!(x.is_ascii_digit());
                let x = (x - b'0') as _;
                Ok(Self::Divide(x))
            }
            [b'[', x, b'-', b'>', y, b']'] => {
                assert!(x.is_ascii_digit());
                assert!(y.is_ascii_digit());
                let x = (x - b'0') as _;
                let y = (y - b'0') as _;
                Ok(Self::Replace(x, y))
            }
            [b'[', x, b']'] => {
                assert!(x.is_ascii_digit());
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
    values: Vec<usize>,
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
    fn insert(&mut self, x: usize) -> bool {
        let is_new = !self.contains(&x);
        if is_new {
            self.values.push(x);
            self.is_set[x] = true;
        }

        is_new
    }

    /// Checks if the value has been inserted.
    fn contains(&self, x: &usize) -> bool {
        self.is_set[*x]
    }
}

impl<const N: usize> IntoIterator for BitSet<N> {
    type Item = usize;
    type IntoIter = vec::IntoIter<Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.values.into_iter()
    }
}

/// DFS for part 1.
fn dfs_part_1<const N: usize>(
    seen: &mut BitSet<N>,
    buttons: &[Button],
    current: i32,
    turns_remaining: usize,
) {
    seen.insert(current as _);
    if turns_remaining == 0 {
        return;
    }

    for button in buttons {
        let next_value = apply_button(button, current);

        dfs_part_1(seen, buttons, next_value, turns_remaining - 1);
    }
}

/// DFS for part 2.
fn dfs_part_2<const N: usize>(seen: &mut BitSet<N>, buttons: &[Button], current: i32) {
    if !seen.insert(current as _) {
        return;
    }

    for button in buttons {
        let next_value = apply_button(button, current);
        if next_value > 9_999 {
            continue;
        }

        dfs_part_2(seen, buttons, next_value);
    }
}

/// Day 5 solver.
pub struct Solver;

impl super::Solver for Solver {
    fn day() -> u8 {
        5
    }

    fn part_1<R: BufRead>(reader: &mut R) -> Result<i32> {
        let buttons = get_buttons(reader)?;

        const MAX_VALUE: usize = 1_000;
        let mut seen = BitSet::<MAX_VALUE>::new();
        dfs_part_1(&mut seen, &buttons, 0, 3);

        Ok(seen.into_iter().sum::<usize>() as _)
    }

    fn part_2<R: BufRead>(reader: &mut R) -> Result<i32> {
        let buttons = get_buttons(reader)?;

        const MAX_VALUE: usize = 10_000;
        let mut seen = BitSet::<MAX_VALUE>::new();
        dfs_part_2(&mut seen, &buttons, 0);

        Ok(seen.into_iter().sum::<usize>() as _)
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
        4268
    )]
    fn test_part_1(#[case] input: &str, #[case] expected: i32) {
        let mut reader = io::Cursor::new(input);

        let result = Solver::part_1(&mut reader).expect("Solver should not fail.");
        assert_eq!(expected, result);
    }

    #[rstest]
    #[case(
        dedent!("
            [9] [*9] [/2] [1->9] [oct] [bksp]
        "),
        35332647,
    )]
    fn test_part_2(#[case] input: &str, #[case] expected: i32) {
        let mut reader = io::Cursor::new(input);

        let result = Solver::part_2(&mut reader).expect("Solver should not fail.");
        assert_eq!(expected, result);
    }
}
