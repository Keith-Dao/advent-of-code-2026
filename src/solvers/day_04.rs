//! The day 4 solver.

use super::Result;
use std::io::BufRead;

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

            let mut cost = line.len();
            for length in 1..line.len() {
                let mut substr = line
                    .as_bytes()
                    .iter()
                    .take(length)
                    .copied()
                    .collect::<Vec<_>>();
                let mut i = 0;
                let mut is_valid = true;
                for c in line.bytes() {
                    if substr[i] == b'?' {
                        substr[i] = c;
                    }

                    if c != b'?' && c != substr[i] {
                        is_valid = false;
                        break;
                    }

                    i += 1;
                    i %= length;
                }

                if is_valid {
                    cost = length;
                    break;
                }
            }

            result += cost;
        }

        Ok(result as _)
    }

    fn part_2<R: BufRead>(reader: &mut R) -> Result<i32> {
        let mut full = String::new();
        for line in reader.lines() {
            let line = line?;
            if line.is_empty() {
                continue;
            }

            full.push_str(&line);
        }

        let mut result = 0;
        for length in 1..full.len() {
            let mut substr = full
                .as_bytes()
                .iter()
                .take(length)
                .copied()
                .collect::<Vec<_>>();
            let mut i = 0;
            let mut is_valid = true;
            for c in full.bytes() {
                if substr[i] == b'?' {
                    substr[i] = c;
                }

                if c != b'?' && c != substr[i] {
                    is_valid = false;
                    break;
                }

                i += 1;
                i %= length;
            }

            if is_valid {
                result = length;
                break;
            }
        }

        Ok(result as _)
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
