//! The day 5 solver.

use super::{InputFileError, Result};
use std::collections::HashSet;
use std::io::BufRead;

fn dfs_part_1(seen: &mut HashSet<i32>, buttons: &[String], current: i32, turns_remaining: usize) {
    seen.insert(current);
    if turns_remaining == 0 {
        return;
    }

    for button in buttons {
        let next_value = match button.as_str() {
            "oct" => format!("{:o}", current)
                .parse::<i32>()
                .expect("Octal is valid"),
            "bksp" => {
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
            b if b.starts_with('*') => current * b[1..].parse::<i32>().unwrap(),
            b if b.starts_with('/') => current / b[1..].parse::<i32>().unwrap(),
            b if b.contains("->") => {
                let nums = b
                    .split("->")
                    .map(|x| {
                        assert!(x.len() == 1);
                        x.as_bytes()[0]
                    })
                    .collect::<Vec<_>>();
                assert!(nums.len() == 2);
                let mut next_digits = current.to_string().into_bytes();
                for x in next_digits.iter_mut() {
                    if *x == nums[0] {
                        *x = nums[1];
                    }
                }
                String::from_utf8(next_digits)
                    .expect("Valid utf8")
                    .parse::<i32>()
                    .unwrap()
            }
            b => {
                let x = b.parse::<i32>().unwrap();
                if current == 0 {
                    x
                } else {
                    let mut next_digits = current.to_string().into_bytes();
                    next_digits.extend(x.to_string().as_bytes());

                    String::from_utf8(next_digits)
                        .expect("Valid utf8")
                        .parse::<i32>()
                        .unwrap()
                }
            }
        };
        dfs_part_1(seen, buttons, next_value, turns_remaining - 1);
    }
}

fn dfs_part_2(seen: &mut HashSet<i32>, buttons: &[String], current: i32) {
    if !seen.insert(current) {
        return;
    }

    for button in buttons {
        let next_value = match button.as_str() {
            "oct" => format!("{:o}", current)
                .parse::<i32>()
                .expect("Octal is valid"),
            "bksp" => {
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
            b if b.starts_with('*') => current * b[1..].parse::<i32>().unwrap(),
            b if b.starts_with('/') => current / b[1..].parse::<i32>().unwrap(),
            b if b.contains("->") => {
                let nums = b
                    .split("->")
                    .map(|x| {
                        assert!(x.len() == 1);
                        x.as_bytes()[0]
                    })
                    .collect::<Vec<_>>();
                assert!(nums.len() == 2);
                let mut next_digits = current.to_string().into_bytes();
                for x in next_digits.iter_mut() {
                    if *x == nums[0] {
                        *x = nums[1];
                    }
                }
                String::from_utf8(next_digits)
                    .expect("Valid utf8")
                    .parse::<i32>()
                    .unwrap()
            }
            b => {
                let x = b.parse::<i32>().unwrap();
                if current == 0 {
                    x
                } else {
                    let mut next_digits = current.to_string().into_bytes();
                    next_digits.extend(x.to_string().as_bytes());

                    String::from_utf8(next_digits)
                        .expect("Valid utf8")
                        .parse::<i32>()
                        .unwrap()
                }
            }
        };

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
        let mut buttons = Vec::new();

        for line in reader.lines() {
            let line = line.map_err(InputFileError::from)?;
            if line.is_empty() {
                continue;
            }

            buttons = line
                .split(" ")
                .map(|x| x[1..x.len() - 1].to_string())
                .collect::<Vec<_>>();
            break;
        }

        let mut values = HashSet::<i32>::new();
        dfs_part_1(&mut values, &buttons, 0, 3);

        Ok(values.into_iter().sum())
    }

    fn part_2<R: BufRead>(reader: &mut R) -> Result<i32> {
        let mut buttons = Vec::new();

        for line in reader.lines() {
            let line = line.map_err(InputFileError::from)?;
            if line.is_empty() {
                continue;
            }

            buttons = line
                .split(" ")
                .map(|x| x[1..x.len() - 1].to_string())
                .collect::<Vec<_>>();
            break;
        }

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
