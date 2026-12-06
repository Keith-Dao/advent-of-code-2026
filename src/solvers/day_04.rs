//! The day 4 solver.

use super::{InputFileError, Result};
use std::io::BufRead;

/// The wildcard symbol.
const WILDCARD: u8 = b'?';

/// Gets the smallest repeating pattern length in the barcode.
fn get_smallest_repeating_pattern_length(barcode: &str, pattern: &mut [u8]) -> usize {
    for pattern_length in 1..barcode.len() {
        pattern[..pattern_length].copy_from_slice(&barcode.as_bytes()[..pattern_length]);

        let mut is_valid = true;
        for (c, i) in barcode
            .bytes()
            .skip(pattern_length)
            .zip((0..pattern_length).cycle())
        {
            match (c, pattern[i]) {
                (WILDCARD, _) => (),
                (c, WILDCARD) => pattern[i] = c,
                (c, expected_c) if c == expected_c => (),
                _ => {
                    is_valid = false;
                    break;
                }
            }
        }

        if is_valid {
            return pattern_length;
        }
    }

    barcode.len()
}

/// Day 4 solver.
pub struct Solver;

impl super::Solver for Solver {
    fn day() -> u8 {
        4
    }

    fn part_1<R: BufRead>(reader: &mut R) -> Result<String> {
        let mut result = 0;
        let mut pattern = vec![];
        for line in reader.lines() {
            let line = line.map_err(InputFileError::from)?;
            if line.is_empty() {
                continue;
            }

            if line.len() > pattern.len() {
                pattern.resize(line.len(), WILDCARD);
            }
            result += get_smallest_repeating_pattern_length(&line, &mut pattern);
        }

        Ok(result.to_string())
    }

    fn part_2<R: BufRead>(reader: &mut R) -> Result<String> {
        let mut barcode = String::new();
        for line in reader.lines() {
            let line = line.map_err(InputFileError::from)?;
            if line.is_empty() {
                continue;
            }

            barcode.push_str(&line);
        }

        let mut pattern = vec![WILDCARD; barcode.len()];
        Ok(get_smallest_repeating_pattern_length(&barcode, &mut pattern).to_string())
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
            rgbrgbrgbr
            ?rv
            o??v???y
            ??bg?v??
            ??b?????
            ???
        "),
        "16"
    )]
    fn test_part_1(#[case] input: &str, #[case] expected: &str) {
        let mut reader = io::Cursor::new(input);

        let result = Solver::part_1(&mut reader).expect("Solver should not fail.");
        assert_eq!(expected, result);
    }

    #[rstest]
    #[case(
        dedent!("
            rro??
            ?g
            ?g???
            ??r?????
            ??g?
            ??
            yy?v?o
            ???v
            b?g??
            ?y??v?or
            ????r?o
            ??
            ?????
            ?r??v?r
        "),
        "16",
    )]
    fn test_part_2(#[case] input: &str, #[case] expected: &str) {
        let mut reader = io::Cursor::new(input);

        let result = Solver::part_2(&mut reader).expect("Solver should not fail.");
        assert_eq!(expected, result);
    }
}
