//! The day 1 solver.

use super::{InputFileResult, Result};
use std::collections::HashMap;
use std::io::{BufRead, Seek, SeekFrom};

/// Creates a mapping from id to number of times it appears.
///
/// # Errors
///
/// IO errors from line reads.
fn get_id_frequencies<R: BufRead>(reader: &mut R) -> InputFileResult<HashMap<i32, i32>> {
    let mut counter = HashMap::new();
    for line in reader.lines() {
        let line = line?;
        if line.is_empty() {
            continue;
        }

        let x = line.parse().expect("Input lines are all numbers.");
        *counter.entry(x).or_default() += 1;
    }

    Ok(counter)
}

/// Candidate to be selected for the final product.
///
/// Ordering is done based on the id frequency.
#[derive(PartialEq, Eq, PartialOrd, Ord, Copy, Clone)]
struct Candidate {
    /// The number of times the [`Candidate::id`] has appeared.
    count: i32,

    /// The id.
    id: i32,
}

impl Candidate {
    /// Makes a dummy candidate with the minimum frequency.
    fn min() -> Self {
        Self { count: 0, id: 0 }
    }

    /// Makes a dummy candidate with the maximum frequency.
    fn max() -> Self {
        Self {
            count: i32::MAX,
            id: 0,
        }
    }
}

impl From<(i32, i32)> for Candidate {
    /// Converts a counter key-value tuple into a candidate.
    fn from((id, count): (i32, i32)) -> Self {
        Self { count, id }
    }
}

/// Day 1 solver.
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
        1
    }

    fn part_1(&mut self) -> Result<String> {
        let counter = get_id_frequencies(&mut self.reader)?;

        let mut candidates = [Candidate::min(); 3];

        for candidate in counter {
            let candidate = Candidate::from(candidate);
            if candidate > candidates[0] {
                candidates[2] = candidates[1];
                candidates[1] = candidates[0];
                candidates[0] = candidate;
            } else if candidate > candidates[1] {
                candidates[2] = candidates[1];
                candidates[1] = candidate;
            } else if candidate > candidates[2] {
                candidates[2] = candidate;
            }
        }

        Ok(candidates
            .into_iter()
            .map(|candidate| candidate.id)
            .product::<i32>()
            .to_string())
    }

    fn part_2(&mut self) -> Result<String> {
        let counter = get_id_frequencies(&mut self.reader)?;
        let mut candidates = [Candidate::max(); 3];

        for candidate in counter {
            let candidate = Candidate::from(candidate);
            if candidate < candidates[0] {
                candidates[2] = candidates[1];
                candidates[1] = candidates[0];
                candidates[0] = candidate;
            } else if candidate < candidates[1] {
                candidates[2] = candidates[1];
                candidates[1] = candidate;
            } else if candidate < candidates[2] {
                candidates[2] = candidate;
            }
        }

        Ok(candidates
            .into_iter()
            .map(|candidate| candidate.id)
            .product::<i32>()
            .to_string())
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
            57
            57
            55
            57
            76
            78
            57
            45
            43
            78
            43
            76
            43
            78
            57
            45
            57
            76
            43
            43
            76
        "),
        "186276"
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
            57
            57
            55
            57
            76
            78
            57
            45
            43
            78
            43
            76
            43
            78
            57
            45
            57
            76
            43
            43
            76
        "),
        "193050"
    )]
    fn test_part_2(#[case] input: &str, #[case] expected: &str) {
        let reader = io::Cursor::new(input);
        let mut solver = Solver::new(reader);

        let result = solver.part_2().expect("Solver should not fail.");

        assert_eq!(expected, result);
    }
}
