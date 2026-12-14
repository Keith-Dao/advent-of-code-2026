//! The day 8 solver.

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
        return Err(InputFileError::InvalidInput(
            "Missing seed line.".to_string(),
        ));
    }

    let seed = buffer
        .split_once(": ")
        .ok_or(InputFileError::InvalidInput("Missing seed.".to_string()))?
        .1
        .trim()
        .to_string();

    buffer.clear();
    if reader.read_line(&mut buffer)? == 0 {
        return Err(InputFileError::InvalidInput(
            "Missing position start line.".to_string(),
        ));
    }

    let start = buffer
        .split_once(": ")
        .ok_or(InputFileError::InvalidInput(
            "Missing start position.".to_string(),
        ))?
        .1
        .trim()
        .parse()?;

    buffer.clear();
    if reader.read_line(&mut buffer)? == 0 {
        return Err(InputFileError::InvalidInput(
            "Missing length line.".to_string(),
        ));
    }

    let length = buffer
        .split_once(": ")
        .ok_or(InputFileError::InvalidInput("Missing length.".to_string()))?
        .1
        .trim()
        .parse()?;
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
        let n = seed.len();

        let mut result = vec![0u8; length];
        for offset in 0..length {
            let mut current_index = start + offset;
            while current_index > n {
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
                let step_number = ((8 * (current_index - n)).isqrt() + 1) / 2;
                let length_after_step = n + step_number * (step_number + 1) / 2;
                let step_sequence_offset = length_after_step - current_index;

                current_index = step_number + step_sequence_offset;
            }

            result[offset] = seed.as_bytes()[current_index - 1];
        }

        Ok(String::from_utf8(result)
            .expect("Result is built from input seed, which should be valid ASCII characters."))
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
        self.reader.seek(SeekFrom::Start(0))?;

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
