//! The day 12 solver.

#![allow(unused)]

use super::{InputFileResult, Result};
use std::io::{BufRead, Seek, SeekFrom};

/// Day 12 solver.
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
        12
    }

    fn part_1(&mut self) -> Result<String> {
        todo!();
    }

    fn part_2(&mut self) -> Result<String> {
        todo!();
    }
}
