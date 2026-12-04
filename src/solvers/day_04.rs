//! The day 4 solver.

use super::Result;
use std::io::BufRead;

/// The wildcard symbol.
const WILDCARD: u8 = b'?';

/// Gets the smallest repeating substring length.
fn get_smallest_repeating_substring_length(barcode: String) -> usize {
    for length in 1..barcode.len() {
        let mut substr = barcode
            .as_bytes()
            .iter()
            .take(length)
            .copied()
            .collect::<Vec<_>>();
        let mut i = 0;

        let mut is_valid = true;
        for c in barcode.bytes().skip(length) {
            match (substr[i], c) {
                (_, WILDCARD) => (),
                (WILDCARD, c) => substr[i] = c,
                (expected_c, c) if expected_c == c => (),
                _ => {
                    is_valid = false;
                    break;
                }
            };

            i += 1;
            i %= length;
        }

        if is_valid {
            return length;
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

    fn part_1<R: BufRead>(reader: &mut R) -> Result<i32> {
        let mut result = 0;
        for line in reader.lines() {
            let line = line?;
            if line.is_empty() {
                continue;
            }

            result += get_smallest_repeating_substring_length(line);
        }

        Ok(result as _)
    }

    fn part_2<R: BufRead>(reader: &mut R) -> Result<i32> {
        let mut barcode = String::new();
        for line in reader.lines() {
            let line = line?;
            if line.is_empty() {
                continue;
            }

            barcode.push_str(&line);
        }

        Ok(get_smallest_repeating_substring_length(barcode) as _)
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
        16
    )]
    fn test_part_1(#[case] input: &str, #[case] expected: i32) {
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
        16,
    )]
    fn test_part_2(#[case] input: &str, #[case] expected: i32) {
        let mut reader = io::Cursor::new(input);

        let result = Solver::part_2(&mut reader).expect("Solver should not fail.");
        assert_eq!(expected, result);
    }
}
