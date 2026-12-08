//! The day 8 solver.

#![allow(unused)]

use super::{InputFileError, InputFileResult, Result};
use std::io::{BufRead, Seek, SeekFrom};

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
        let mut buffer = String::new();
        if self
            .reader
            .read_line(&mut buffer)
            .map_err(InputFileError::from)?
            == 0
        {
            Err(InputFileError::InvalidInput("Invalid input".to_string()))?
        }

        let seed = buffer.split(": ").skip(1).next().unwrap();
        let seed = seed.trim().to_string();
        buffer.clear();

        if self
            .reader
            .read_line(&mut buffer)
            .map_err(InputFileError::from)?
            == 0
        {
            Err(InputFileError::InvalidInput("Invalid input".to_string()))?
        }

        let start = buffer.split(": ").skip(1).next().unwrap();
        let start = start
            .trim()
            .parse::<usize>()
            .map_err(InputFileError::from)?
            - 1;
        buffer.clear();

        if self
            .reader
            .read_line(&mut buffer)
            .map_err(InputFileError::from)?
            == 0
        {
            Err(InputFileError::InvalidInput("Invalid input".to_string()))?
        }

        let length = buffer.split(": ").skip(1).next().unwrap();
        let length = length
            .trim()
            .parse::<usize>()
            .map_err(InputFileError::from)?;
        buffer.clear();

        let mut result = seed;
        let mut step = 0;
        while result.len() < start + length {
            step += 1;
            let segment = &result[step - 1..step * 2 - 1]
                .chars()
                .rev()
                .collect::<String>();
            result.push_str(segment);
        }

        Ok(result[start..start + length].to_string())
    }

    fn part_2(&mut self) -> Result<String> {
        let mut buffer = String::new();
        if self
            .reader
            .read_line(&mut buffer)
            .map_err(InputFileError::from)?
            == 0
        {
            Err(InputFileError::InvalidInput("Invalid input".to_string()))?
        }

        let seed = buffer.split(": ").skip(1).next().unwrap();
        let seed = seed.trim().to_string();
        buffer.clear();

        if self
            .reader
            .read_line(&mut buffer)
            .map_err(InputFileError::from)?
            == 0
        {
            Err(InputFileError::InvalidInput("Invalid input".to_string()))?
        }

        let offset: usize = 10_000_0000_000_000;

        let start = buffer.split(": ").skip(1).next().unwrap();
        let start = start
            .trim()
            .parse::<usize>()
            .map_err(InputFileError::from)?
            + offset;
        buffer.clear();

        if self
            .reader
            .read_line(&mut buffer)
            .map_err(InputFileError::from)?
            == 0
        {
            Err(InputFileError::InvalidInput("Invalid input".to_string()))?
        }

        let length = buffer.split(": ").skip(1).next().unwrap();
        let length = length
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
