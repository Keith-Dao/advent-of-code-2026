//! The day 2 solver.

use super::{InputFileError, InputFileResult, Result};
use std::io::{BufRead, Seek, SeekFrom};

/// The waypoint cycle order.
const WAYPOINT_CYCLE: &str = "roygbv";

/// Size for waypoint mapping.
///
/// All waypoints are guaranteed to be a lowercase alphabet.
const ALPHABET_SIZE: usize = 26;
/// Sentinel value for a waypoint that does not have an index.
const MISSING_VALUE: usize = usize::MAX;
/// The mapping from waypoint letter to its index in the cycle.
///
/// Use [`get_index`] to convert a waypoint to its index and handle invalid states.
const WAYPOINT_TO_INDEX: [usize; ALPHABET_SIZE] = {
    let mut mapping = [MISSING_VALUE; ALPHABET_SIZE];

    let mut i = 0;
    while i < WAYPOINT_CYCLE.len() {
        let j = (WAYPOINT_CYCLE.as_bytes()[i] - b'a') as usize;
        mapping[j] = i;
        i += 1;
    }

    mapping
};

/// Converts a waypoint to to its index in the cycle.
const fn get_index(waypoint: char) -> usize {
    let waypoint = waypoint as u8;
    assert!(
        b'a' <= waypoint && waypoint <= b'z',
        "Waypoint must be a lowercase alphabet.",
    );

    let index = WAYPOINT_TO_INDEX[(waypoint - b'a') as usize];
    assert!(index != MISSING_VALUE, "Waypoint is not valid.");

    index
}

/// Gets the distance from the source waypoint to the next destination waypoint.
///
/// If source and destination is the same, the distance will be the full waypoint cycle.
const fn get_distance(source_index: usize, mut destination_index: usize) -> usize {
    if destination_index <= source_index {
        destination_index += WAYPOINT_CYCLE.len();
    }

    destination_index - source_index
}

/// Day 2 solver.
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
        2
    }

    fn part_1(&mut self) -> Result<String> {
        let line = self
            .reader
            .by_ref()
            .lines()
            .next()
            .expect("Input has one line.")
            .map_err(InputFileError::from)?;

        let mut result = 0;
        let mut current = get_index('r');
        for c in line.chars() {
            let target = get_index(c);
            result += get_distance(current, target);
            current = target;
        }

        Ok(result.to_string())
    }

    fn part_2(&mut self) -> Result<String> {
        let line = self
            .reader
            .by_ref()
            .lines()
            .next()
            .expect("Input has one line.")
            .map_err(InputFileError::from)?;

        let mut seen_waypoints = 0usize;
        let mut result = 0;
        for c in line.chars() {
            let order = get_index(c);
            let mask = 1 << order;
            if seen_waypoints & mask != 0 {
                result += WAYPOINT_CYCLE.len();
            } else {
                seen_waypoints |= mask;
            }
        }

        let mut current = get_index('r');
        let cycle_length = WAYPOINT_CYCLE.len();
        for offset in 0..cycle_length {
            let target = (cycle_length - offset) % cycle_length;
            if seen_waypoints & (1 << target) == 0 {
                continue;
            }

            result += get_distance(current, target);
            current = target;
        }

        Ok(result.to_string())
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;
    use std::io;

    use crate::solvers::Solver as _;

    use super::*;

    #[rstest]
    #[case("obbvb", "16")]
    #[case("roygbv", "11")]
    #[case("vbgyor", "30")]
    #[case("vvvvvv", "35")]
    fn test_part_1(#[case] input: &str, #[case] expected: &str) {
        let reader = io::Cursor::new(input);
        let mut solver = Solver::new(reader);

        let result = solver.part_1().expect("Solver should not fail.");

        assert_eq!(expected, result);
    }

    #[rstest]
    #[case("rybryb", "32")]
    #[case("vrvbvg", "33")]
    #[case("groovyyoyo", "55")]
    #[case("roygbvroygbvroygbv", "103")]
    fn test_part_2(#[case] input: &str, #[case] expected: &str) {
        let reader = io::Cursor::new(input);
        let mut solver = Solver::new(reader);

        let result = solver.part_2().expect("Solver should not fail.");

        assert_eq!(expected, result);
    }
}
