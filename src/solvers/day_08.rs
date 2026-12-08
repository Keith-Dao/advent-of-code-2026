//! The day 8 solver.

#![allow(unused)]

use super::{InputFileError, InputFileResult, Result};
use std::io::{BufRead, Seek, SeekFrom};

/// Solver with an optional start offset.
fn solve<R: BufRead>(reader: &mut R, start_offset: usize) -> Result<String> {
    {
        let mut buffer = String::with_capacity(25);
        if reader
            .read_line(&mut buffer)
            .map_err(InputFileError::from)?
            == 0
        {
            Err(InputFileError::InvalidInput(
                "Missing seed line.".to_string(),
            ))?
        }

        let seed = buffer
            .split(": ")
            .skip(1)
            .next()
            .ok_or(InputFileError::InvalidInput("Missing seed.".to_string()))?
            .trim()
            .to_string();

        buffer.clear();
        if reader
            .read_line(&mut buffer)
            .map_err(InputFileError::from)?
            == 0
        {
            Err(InputFileError::InvalidInput(
                "Missing position start line.".to_string(),
            ))?
        }

        let start = buffer
            .split(": ")
            .skip(1)
            .next()
            .ok_or(InputFileError::InvalidInput(
                "Missing start position.".to_string(),
            ))?
            .trim()
            .parse::<usize>()
            .map_err(InputFileError::from)?
            + start_offset;

        buffer.clear();
        if reader
            .read_line(&mut buffer)
            .map_err(InputFileError::from)?
            == 0
        {
            Err(InputFileError::InvalidInput(
                "Missing length line.".to_string(),
            ))?
        }

        let length = buffer
            .split(": ")
            .skip(1)
            .next()
            .ok_or(InputFileError::InvalidInput("Missing length.".to_string()))?
            .trim()
            .parse::<usize>()
            .map_err(InputFileError::from)?;
        buffer.clear();

        let mut result = vec![0u8; length];

        for offset in 0..length {
            let mut current_index = start + offset;
            while current_index > seed.len() {
                let step_number = (((1.0 + 8.0 * (current_index - seed.len()) as f32).sqrt() - 1.0)
                    / 2.0)
                    .ceil() as usize;

                let delta_from_step_sequence_start =
                    seed.len() + step_number * (step_number + 1) / 2 - current_index;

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
