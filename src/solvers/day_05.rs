//! The day 5 solver.

use super::{InputFileError, InputFileResult, Result};
use std::collections::HashSet;
use std::io::BufRead;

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

    fn try_from(value: &str) -> InputFileResult<Self> {
        match &value[1..value.len() - 1] {
            "oct" => Ok(Self::Octal),
            "bksp" => Ok(Self::Backspace),
            c if c.as_bytes()[0] == b'*' => {
                let value = c[1..].parse()?;
                Ok(Self::Multiply(value))
            }
            c if c.as_bytes()[0] == b'/' => {
                let value = c[1..].parse()?;
                Ok(Self::Divide(value))
            }
            c if c.as_bytes().len() >= 3 && c.as_bytes()[1..3] == [b'-', b'>'] => {
                let initial_value = c[..1].parse()?;
                let replace_value = c[3..].parse()?;
                Ok(Self::Replace(initial_value, replace_value))
            }
            c => {
                let value = c.parse()?;
                Ok(Self::Append(value))
            }
        }
    }
}

/// Parses the buttons from the input.
fn get_buttons<R: BufRead>(reader: &mut R) -> InputFileResult<Vec<Button>> {
    reader
        .lines()
        .map_while(std::result::Result::ok)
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
    match button {
        Button::Octal => format!("{:o}", current)
            .parse::<i32>()
            .expect("Octal is valid"),
        Button::Backspace => {
            let mut next_digits = current.to_string().into_bytes();
            next_digits.pop();
            if next_digits.is_empty() {
                0
            } else {
                String::from_utf8(next_digits)
                    .expect("Valid utf8")
                    .parse::<i32>()
                    .unwrap()
            }
        }
        Button::Multiply(x) => current * x,
        Button::Divide(x) => current / x,
        Button::Replace(x, y) => {
            let x = x.to_string().as_bytes()[0];
            let y = y.to_string().as_bytes()[0];
            let mut next_digits = current.to_string().into_bytes();
            for digit in next_digits.iter_mut() {
                if *digit == x {
                    *digit = y;
                }
            }
            String::from_utf8(next_digits)
                .expect("Valid utf8")
                .parse::<i32>()
                .unwrap()
        }
        Button::Append(x) => {
            if current == 0 {
                *x
            } else {
                let mut next_digits = current.to_string().into_bytes();
                next_digits.extend(x.to_string().as_bytes());

                String::from_utf8(next_digits)
                    .expect("Valid utf8")
                    .parse::<i32>()
                    .unwrap()
            }
        }
    }
}

/// DFS for part 1.
fn dfs_part_1(seen: &mut HashSet<i32>, buttons: &[Button], current: i32, turns_remaining: usize) {
    seen.insert(current);
    if turns_remaining == 0 {
        return;
    }

    for button in buttons {
        let next_value = apply_button(button, current);

        dfs_part_1(seen, buttons, next_value, turns_remaining - 1);
    }
}

/// DFS for part 2.
fn dfs_part_2(seen: &mut HashSet<i32>, buttons: &[Button], current: i32) {
    if !seen.insert(current) {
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

        let mut values = HashSet::<i32>::new();
        dfs_part_1(&mut values, &buttons, 0, 3);

        Ok(values.into_iter().sum())
    }

    fn part_2<R: BufRead>(reader: &mut R) -> Result<i32> {
        let buttons = get_buttons(reader)?;
        let mut values = HashSet::<i32>::new();
        dfs_part_2(&mut values, &buttons, 0);

        Ok(values.into_iter().sum())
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
