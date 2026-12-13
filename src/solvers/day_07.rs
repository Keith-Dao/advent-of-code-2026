//! The day 7 solver.

use super::{InputFileError, InputFileResult, Result};
use complex_number::ComplexNumber;
use hash::{BuildU64Hasher, U64HashMap};
use std::collections::HashMap;
use std::io::{BufRead, Seek, SeekFrom};

/// Module for the complex number.
mod complex_number {
    use std::ops::{Add, Div, DivAssign, Mul, Neg, Sub, SubAssign};

    /// A complex number.
    #[derive(Clone, Copy)]
    pub(super) struct ComplexNumber {
        /// The real component of the complex number.
        pub(super) real: f32,

        /// The imaginary component of the complex number.
        pub(super) img: f32,
    }

    impl ComplexNumber {
        /// Creates a new complex number.
        pub(super) fn new(real: f32, img: f32) -> Self {
            Self { real, img }
        }

        /// Gets the squared magnitude of the complex number.
        pub(super) fn magnitude_squared(&self) -> f32 {
            self.real.powi(2) + self.img.powi(2)
        }

        /// Gets the conjugate of the complex number.
        pub(super) fn conjugate(&self) -> Self {
            Self {
                real: self.real,
                img: -self.img,
            }
        }
    }

    impl Default for ComplexNumber {
        fn default() -> Self {
            Self {
                real: 0.0,
                img: 0.0,
            }
        }
    }

    impl Add for ComplexNumber {
        type Output = Self;

        fn add(self, rhs: Self) -> Self::Output {
            Self {
                real: self.real + rhs.real,
                img: self.img + rhs.img,
            }
        }
    }

    impl Sub for ComplexNumber {
        type Output = Self;

        fn sub(self, rhs: Self) -> Self::Output {
            Self {
                real: self.real - rhs.real,
                img: self.img - rhs.img,
            }
        }
    }

    impl SubAssign for ComplexNumber {
        fn sub_assign(&mut self, rhs: Self) {
            *self = *self - rhs
        }
    }

    impl Neg for ComplexNumber {
        type Output = Self;

        fn neg(self) -> Self::Output {
            Self {
                real: -self.real,
                img: -self.img,
            }
        }
    }

    impl Mul<ComplexNumber> for ComplexNumber {
        type Output = ComplexNumber;

        fn mul(self, rhs: ComplexNumber) -> Self::Output {
            Self {
                real: self.real * rhs.real - self.img * rhs.img,
                img: self.real * rhs.img + self.img * rhs.real,
            }
        }
    }

    impl Div for ComplexNumber {
        type Output = Self;

        fn div(self, rhs: Self) -> Self::Output {
            let numerator = self * rhs.conjugate();
            let denominator = rhs * rhs.conjugate();

            Self {
                real: numerator.real / denominator.real,
                img: numerator.img / denominator.real,
            }
        }
    }

    impl DivAssign for ComplexNumber {
        fn div_assign(&mut self, rhs: Self) {
            *self = *self / rhs;
        }
    }
}

/// Module for the custom hash.
mod hash {
    use std::collections::HashMap;
    use std::hash::{BuildHasher, Hasher};

    /// A simple hash for u64.
    pub(super) struct U64Hasher {
        state: u64,
    }

    impl Hasher for U64Hasher {
        fn write(&mut self, _bytes: &[u8]) {
            panic!("Invalid usage. Please use write_u64.")
        }

        fn write_u64(&mut self, i: u64) {
            let mut result = self.state ^ i;
            result = result.wrapping_mul(0x9E37_79B9_7F4A_7C15);
            result ^= result >> 32;
            self.state = result
        }

        fn finish(&self) -> u64 {
            self.state
        }
    }

    /// The builder for the simple u64 hasher.
    #[derive(Default)]
    pub(super) struct BuildU64Hasher;

    impl BuildHasher for BuildU64Hasher {
        type Hasher = U64Hasher;

        fn build_hasher(&self) -> Self::Hasher {
            U64Hasher { state: 0 }
        }
    }

    /// The type alias for a hashmap using the simple u64 hasher.
    pub(super) type U64HashMap<K, V> = HashMap<K, V, BuildU64Hasher>;
}

fn gaussian_elimination(
    target_row: &mut Vec<(u64, ComplexNumber)>,
    pivot_row: &Vec<(u64, ComplexNumber)>,
    pivot_point: &u64,
) {
    if let Ok(i) = target_row.binary_search_by_key(&pivot_point, |(key, _)| key)
        && let (_, f) = target_row[i]
        && f.magnitude_squared() > 1e-9
    {
        let mut i = 0;

        let mut new_values = Vec::new();
        for &(key, value) in pivot_row {
            while i < target_row.len() && target_row[i].0 < key {
                i += 1;
            }

            let value = f * value;
            if i == target_row.len() || target_row[i].0 != key {
                new_values.push((key, -value));
            } else {
                target_row[i].1 -= value;
                i += 1;
            }
        }

        let mut i = 0;
        while i < target_row.len() {
            if target_row[i].1.magnitude_squared() <= 1e-9 {
                target_row.swap_remove(i);
            } else {
                i += 1;
            }
        }
        target_row.extend_from_slice(&new_values);

        target_row.sort_by_key(|x| x.0);
    }
}

/// Extracts the coordinates from a string as a [`ComplexNumber`].
///
/// Errors:
///
/// IO errors from parsing input.
fn extract_coordinates(coords: &str) -> InputFileResult<ComplexNumber> {
    let Some((x, y)) = coords.split_once(',') else {
        Err(format!("Could not extract coordinates from: {}", coords).as_str())?
    };

    let x = x.parse::<i32>()?;
    let y = y.parse::<i32>()?;

    Ok(ComplexNumber::new(x as _, y as _))
}

const fn encode_string(key: &str) -> u64 {
    if key.is_empty() {
        return 0;
    }

    let mut result = 0;
    let mut i = 0;
    while i < key.len() {
        let c = key.as_bytes()[i];
        result = result * 26 + (c - b'A') as u64;
        i += 1;
    }

    result + 1
}

/// Gets the row reductions from the input.
fn get_row_reductions<R: BufRead>(
    reader: &mut R,
) -> InputFileResult<U64HashMap<u64, Vec<(u64, ComplexNumber)>>> {
    let mut row_reductions = HashMap::with_hasher(BuildU64Hasher);

    for line in reader.lines() {
        let line = line.map_err(InputFileError::from)?;
        if line.is_empty() {
            continue;
        }

        let mut row: Vec<(u64, ComplexNumber)> =
            match line.split_whitespace().collect::<Vec<_>>().as_slice() {
                [symbol, _, "at", coords] => [
                    (encode_string(symbol), ComplexNumber::new(1.0, 0.0)),
                    (0, extract_coordinates(coords)?),
                ]
                .into_iter()
                .collect(),
                [symbol, _, delta, _, node] => [
                    (encode_string(symbol), ComplexNumber::new(1.0, 0.0)),
                    (encode_string(node), ComplexNumber::new(-1.0, 0.0)),
                    (0, extract_coordinates(delta)?),
                ]
                .into_iter()
                .collect(),
                [symbol, _, "between", node_a, _, node_b] => [
                    (encode_string(symbol), ComplexNumber::new(1.0, 0.0)),
                    (encode_string(node_a), ComplexNumber::new(-0.5, 0.0)),
                    (encode_string(node_b), ComplexNumber::new(-0.5, 0.0)),
                    (0, ComplexNumber::new(0.0, 0.0)),
                ]
                .into_iter()
                .collect(),
                _ => Err(InputFileError::from(
                    format!("Invalid input line: {}", line).as_str(),
                ))?,
            };
        row.sort_unstable_by_key(|(key, _)| *key);

        let mut i = 0;
        while i < row.len() {
            let (pivot_point, _) = row[i];
            if pivot_point != 0
                && let Some(pivot_row) = row_reductions.get(&pivot_point)
            {
                gaussian_elimination(&mut row, pivot_row, &pivot_point);
                i = 0;
                continue;
            }

            i += 1;
        }

        if let Some(&(pivot_point, pivot_value)) = row
            .iter()
            .filter(|(symbol, location)| *symbol != 0 && location.magnitude_squared() > 1e-9)
            .next()
        {
            for (_, value) in row.iter_mut() {
                *value /= pivot_value;
            }

            for target_row in row_reductions.values_mut() {
                gaussian_elimination(target_row, &row, &pivot_point);
            }

            row_reductions.insert(pivot_point, row);
        }
    }

    Ok(row_reductions)
}

/// Gets the location's coordinates from the row reductions.
///
/// Errors:
///
/// This function will return an [`InputFileError::InvalidInput`] if the requested location cannot
/// be resolved.
fn get_coordinate(
    row_reductions: &U64HashMap<u64, Vec<(u64, ComplexNumber)>>,
    location: &str,
) -> InputFileResult<String> {
    let encoded_location = encode_string(location);

    row_reductions
        .get(&encoded_location)
        .ok_or(InputFileError::InvalidInput(format!(
            "Could not find \"{}\" in row_reductions.",
            location
        )))?
        .iter()
        .filter(|(key, _)| *key == 0)
        .map(|(_, coord)| {
            format!(
                "{},{}",
                coord.real.round_ties_even().trunc(),
                coord.img.round_ties_even().trunc(),
            )
        })
        .next()
        .ok_or(InputFileError::InvalidInput(format!(
            "Could not get answer for \"{}\".",
            location
        )))
}

/// Day 7 solver.
pub struct Solver<R> {
    reader: R,
    row_reductions: Option<U64HashMap<u64, Vec<(u64, ComplexNumber)>>>,
}

impl<R: BufRead> Solver<R> {
    /// Gets the row reductions or makes it if it has not been created.
    ///
    /// Errors:
    ///
    /// See [`get_row_reductions`].
    fn get_or_make_row_reductions(
        &mut self,
    ) -> InputFileResult<&U64HashMap<u64, Vec<(u64, ComplexNumber)>>> {
        if self.row_reductions.is_none() {
            self.row_reductions = Some(get_row_reductions(&mut self.reader)?);
        }

        Ok(self
            .row_reductions
            .as_ref()
            .expect("Row reduction was just created."))
    }
}

impl<R> super::Solver<R> for Solver<R>
where
    R: BufRead + Seek,
{
    fn new(reader: R) -> Self {
        Self {
            reader,
            row_reductions: None,
        }
    }

    fn reset_reader(&mut self) -> InputFileResult<()> {
        self.reader.seek(SeekFrom::Start(0))?;

        Ok(())
    }

    fn day() -> u8 {
        7
    }

    fn part_1(&mut self) -> Result<String> {
        let rows = self.get_or_make_row_reductions()?;

        Ok(get_coordinate(&rows, "SHOVEL")?)
    }

    fn part_2(&mut self) -> Result<String> {
        let rows = self.get_or_make_row_reductions()?;

        Ok(get_coordinate(&rows, "X")?)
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
            A is at 10606,13707
            B is +17,-161 from A
            C is -91,+60 from D
            E is at 10379,13888
            G is +0,-0 from H
            SHOVEL is between F and C
            F is at 9960,13817
            D is between E and B
        "),
        "10185,13797"
    )]
    fn test_part_1(#[case] input: &str, #[case] expected: &str) {
        let reader = io::Cursor::new(input);
        let mut solver = Solver::new(reader);

        let result = solver.part_1().expect("Solver should not fail.");

        assert_eq!(expected, result);
    }

    // #[rstest]
    // #[case(
    //     dedent!("
    //     "),
    //     "0",
    // )]
    // fn test_part_2(#[case] input: &str, #[case] expected: &str) {
    //     let mut reader = io::Cursor::new(input);

    //     let result = Solver::part_2(&mut reader).expect("Solver should not fail.");
    //     assert_eq!(expected, result);
    // }
}
