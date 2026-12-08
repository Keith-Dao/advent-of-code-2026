//! The day 8 solver.

#![allow(unused)]

use super::{InputFileError, InputFileResult, Result};
use std::io::{BufRead, Seek, SeekFrom};

/// The input values.
struct Input {
    seed: String,
    start: usize,
    length: usize,
}

/// Parse the input for the provided values.
fn parse_input<R: BufRead>(reader: &mut R) -> InputFileResult<Input> {
    let mut buffer = String::with_capacity(25);

    if reader.read_line(&mut buffer)? == 0 {
        Err("Missing seed line.")?
    }

    let seed = buffer
        .split(": ")
        .skip(1)
        .next()
        .ok_or("Missing seed.")?
        .trim()
        .to_string();

    buffer.clear();
    if reader.read_line(&mut buffer)? == 0 {
        Err("Missing position start line.")?
    }

    let start = buffer
        .split(": ")
        .skip(1)
        .next()
        .ok_or("Missing start position.")?
        .trim()
        .parse::<usize>()?;

    buffer.clear();
    if reader.read_line(&mut buffer)? == 0 {
        Err("Missing length line.")?
    }

    let length = buffer
        .split(": ")
        .skip(1)
        .next()
        .ok_or("Missing length.")?
        .trim()
        .parse::<usize>()?;
    buffer.clear();

    Ok(Input {
        seed,
        start,
        length,
    })
}

/// Solver with an optional start offset.
fn solve<R: BufRead>(reader: &mut R, start_offset: usize) -> Result<String> {
    {
        let Input {
            seed,
            start,
            length,
        } = parse_input(reader)?;
        let start = start + start_offset;

        let mut result = vec![0u8; length];

        for offset in 0..length {
            let mut current_index = start + offset;
            while current_index > seed.len() {
                // The total length of the string after x steps is:
                // n + x * (x + 1) / 2
                //
                // Since the sequence is reversed, the last character inserted in step S is the same
                // character at index S i.e. c_(total length of string after S steps) = c_(S). This
                // also means the (S - j)th character inserted in step S is the (S + j)th character
                // in the full string.
                //
                // The step number an index is inserted in is given by:
                // S = ceil((-1 + sqrt(1 + 8 * (i - n))) / 2)
                //
                // To avoid using floats, use the property that:
                // ceil(sqrt(x)) = floor(sqrt(x - 1)) + 1 => isqrt(x - 1) + 1
                //
                // Applying the above,
                // S = ceil((-1 + isqrt(8 * (i - n)) + 1) / 2)
                //   = ceil(isqrt(8 * (i - n)) / 2)
                //   = (isqrt(8 * (i - n)) + 1) / 2 # Using integer division here.
                let step_number = ((8 * (current_index - seed.len())).isqrt() + 1) / 2;
                let last_inserted_index_after_steps =
                    seed.len() + step_number * (step_number + 1) / 2;
                let delta_from_step_sequence_start =
                    last_inserted_index_after_steps - current_index;

                current_index = step_number + delta_from_step_sequence_start;
            }

            result[offset] = seed.as_bytes()[current_index - 1];
        }

        Ok(String::from_utf8(result).unwrap())
    }
}

/// Day 8 solver.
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
        self.reader.seek(SeekFrom::Start(0));

        Ok(())
    }

    fn day() -> u8 {
        8
    }

    fn part_1(&mut self) -> Result<String> {
        solve(&mut self.reader, 0)
    }

    fn part_2(&mut self) -> Result<String> {
        let start_offset: usize = 10_000_0000_000_000;
        solve(&mut self.reader, start_offset)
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
            Seed: abcde
            Password start: 60
            Password length: 8
        "),
        "dceacbed"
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
            Seed: abcde
            Password start: 60
            Password length: 8
        "),
        "edebcaac",
    )]
    fn test_part_2(#[case] input: &str, #[case] expected: &str) {
        let reader = io::Cursor::new(input);
        let mut solver = Solver::new(reader);

        let result = solver.part_2().expect("Solver should not fail.");

        assert_eq!(expected, result);
    }
}
