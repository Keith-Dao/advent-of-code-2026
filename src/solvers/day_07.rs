//! The day 7 solver.

use super::{InputFileError, InputFileResult, Result};
use complex_number::ComplexNumber;
use entry::SparseEntry;
use hash::U64HashMap;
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
    pub(super) type U64HashMap<V> = HashMap<u64, V, BuildU64Hasher>;
}

/// Module for a sparse entry.
mod entry {
    use super::complex_number::ComplexNumber;

    #[derive(Clone, Copy)]
    pub(super) struct SparseEntry {
        /// The key of the entry.
        pub(super) key: u64,

        /// The value of the entry.
        pub(super) value: ComplexNumber,
    }

    impl PartialEq for SparseEntry {
        fn eq(&self, other: &Self) -> bool {
            self.key == other.key
        }
    }

    impl Eq for SparseEntry {}

    impl Ord for SparseEntry {
        fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            self.key.cmp(&other.key)
        }
    }

    impl PartialOrd for SparseEntry {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            Some(self.cmp(other))
        }
    }
}

/// The threshold for a near 0 magnitude value.
const MAGNITUDE_THRESHOLD: f32 = 1e-5;

/// Performs row reduction on the target row using the pivot row.
///
/// Assumptions:
///
/// Both the target and pivot rows are sorted by their keys and the keys are unique within their
/// collections.
fn perform_row_reduction(
    target_row: &mut Vec<SparseEntry>,
    pivot_row: &[SparseEntry],
    pivot_point: u64,
) {
    if let Ok(i) = target_row.binary_search_by_key(&pivot_point, |entry| entry.key)
        && let pivot_value = target_row[i].value
        && pivot_value.magnitude_squared() > MAGNITUDE_THRESHOLD
    {
        let mut i = 0;

        let mut new_values = Vec::new();
        for &entry in pivot_row {
            while i < target_row.len() && target_row[i] < entry {
                i += 1;
            }

            let value = pivot_value * entry.value;
            if i == target_row.len() || target_row[i] != entry {
                new_values.push(SparseEntry {
                    key: entry.key,
                    value: -value,
                });
            } else {
                target_row[i].value -= value;
                i += 1;
            }
        }

        let mut i = 0;
        while i < target_row.len() {
            if target_row[i].value.magnitude_squared() <= MAGNITUDE_THRESHOLD {
                target_row.swap_remove(i);
            } else {
                i += 1;
            }
        }
        target_row.extend_from_slice(&new_values);
        target_row.sort();
    }
}

/// Extracts the coordinates from a string as a [`ComplexNumber`].
///
/// Errors:
///
/// IO errors from parsing input.
fn extract_coordinates(coords: &str) -> InputFileResult<ComplexNumber> {
    let Some((x, y)) = coords.split_once(',') else {
        return Err(InputFileError::InvalidInput(format!(
            "Could not extract coordinates from: {}",
            coords
        )));
    };

    let x = x.parse::<i32>()?;
    let y = y.parse::<i32>()?;

    Ok(ComplexNumber::new(x as _, y as _))
}

/// The key used to store the result.
const RESULT_KEY: u64 = 0;

/// Encodes the key into a u64, where the key only consists of uppercase alphabets and at most 6
/// characters long.
fn encode_key(key: &str) -> InputFileResult<u64> {
    let mut result = 0;

    if key.len() > 6 {
        return Err(InputFileError::InvalidInput(
            "Key cannot be over 6 characters.".to_string(),
        ));
    }

    for c in key.bytes() {
        if !c.is_ascii_uppercase() {
            return Err(InputFileError::InvalidInput(
                "Key can only contain uppercase alphabet.".to_string(),
            ));
        }
        result = result * 27 + (c - b'A') as u64 + 1;
    }

    Ok(result)
}

/// Gets the linear equation from an input line.
///
/// Errors:
///
/// The function returns the following errors:
///
/// * [`InputFileError::IOError`] if an IO error occur.
/// * [`InputFileError::IntParseError`] if an integer fails to parse.
fn get_row_from_line(line: &str) -> InputFileResult<Vec<SparseEntry>> {
    let mut row = match line.split_whitespace().collect::<Vec<_>>().as_slice() {
        [symbol, _, "at", coords] => vec![
            SparseEntry {
                key: encode_key(symbol)?,
                value: ComplexNumber::new(1.0, 0.0),
            },
            SparseEntry {
                key: RESULT_KEY,
                value: extract_coordinates(coords)?,
            },
        ],
        [symbol, _, delta, _, node] => vec![
            SparseEntry {
                key: encode_key(symbol)?,
                value: ComplexNumber::new(1.0, 0.0),
            },
            SparseEntry {
                key: encode_key(node)?,
                value: ComplexNumber::new(-1.0, 0.0),
            },
            SparseEntry {
                key: RESULT_KEY,
                value: extract_coordinates(delta)?,
            },
        ],
        [symbol, _, "between", node_a, _, node_b] => vec![
            SparseEntry {
                key: encode_key(symbol)?,
                value: ComplexNumber::new(1.0, 0.0),
            },
            SparseEntry {
                key: encode_key(node_a)?,
                value: ComplexNumber::new(-0.5, 0.0),
            },
            SparseEntry {
                key: encode_key(node_b)?,
                value: ComplexNumber::new(-0.5, 0.0),
            },
            SparseEntry {
                key: RESULT_KEY,
                value: ComplexNumber::new(0.0, 0.0),
            },
        ],
        _ => Err(InputFileError::from(
            format!("Invalid input line: {}", line).as_str(),
        ))?,
    };
    row.sort_unstable();

    Ok(row)
}

/// Gets reduced row echelon form of the linear equations from the input.
///
/// Errors:
///
/// The function returns the following errors:
///
/// * [`InputFileError::IOError`] if an IO error occur.
/// * [`InputFileError::IntParseError`] if an integer fails to parse.
fn get_reduced_row_echelon_form<R: BufRead>(
    reader: &mut R,
) -> InputFileResult<U64HashMap<Vec<SparseEntry>>> {
    let mut reduced_row_echelon_form = U64HashMap::<Vec<SparseEntry>>::default();

    for line in reader.lines() {
        let line = line.map_err(InputFileError::from)?;
        if line.is_empty() {
            continue;
        }

        let mut row = get_row_from_line(&line)?;

        let mut i = 0;
        while i < row.len() {
            let pivot_point = row[i].key;
            if pivot_point != RESULT_KEY
                && let Some(pivot_row) = reduced_row_echelon_form.get(&pivot_point)
            {
                perform_row_reduction(&mut row, pivot_row, pivot_point);
                i = 0;
                continue;
            }

            i += 1;
        }

        if let Some(&SparseEntry {
            key: pivot_point,
            value: pivot_value,
        }) = row.iter().find(|entry| {
            entry.key != RESULT_KEY && entry.value.magnitude_squared() > MAGNITUDE_THRESHOLD
        }) {
            for entry in row.iter_mut() {
                entry.value /= pivot_value;
            }

            for target_row in reduced_row_echelon_form.values_mut() {
                perform_row_reduction(target_row, &row, pivot_point);
            }

            reduced_row_echelon_form.insert(pivot_point, row);
        }
    }

    Ok(reduced_row_echelon_form)
}

/// Gets the key's coordinates from the reduced row echelon form.
///
/// Errors:
///
/// This function will return an [`InputFileError::InvalidInput`] if the requested location cannot
/// be resolved.
fn get_coordinate(
    reduced_row_echelon_form: &U64HashMap<Vec<SparseEntry>>,
    key: &str,
) -> InputFileResult<String> {
    let encoded_key = encode_key(key)?;

    reduced_row_echelon_form
        .get(&encoded_key)
        .ok_or(InputFileError::InvalidInput(format!(
            "Could not find \"{}\" in row_reductions.",
            key
        )))?
        .iter()
        .find(|entry| entry.key == RESULT_KEY)
        .map(|entry| {
            format!(
                "{},{}",
                entry.value.real.round_ties_even().trunc(),
                entry.value.img.round_ties_even().trunc(),
            )
        })
        .ok_or(InputFileError::InvalidInput(format!(
            "Could not get answer for \"{}\".",
            key
        )))
}

/// Day 7 solver.
pub struct Solver<R> {
    reader: R,
    reduced_row_echelon_form: Option<U64HashMap<Vec<SparseEntry>>>,
}

impl<R: BufRead> Solver<R> {
    /// Gets the reduced row echelon form, or makes it if it has not been created.
    ///
    /// Errors:
    ///
    /// See [`get_reduced_row_echelon_form`].
    fn get_or_make_reduced_row_echelon_form(
        &mut self,
    ) -> InputFileResult<&U64HashMap<Vec<SparseEntry>>> {
        if self.reduced_row_echelon_form.is_none() {
            self.reduced_row_echelon_form = Some(get_reduced_row_echelon_form(&mut self.reader)?);
        }

        Ok(self
            .reduced_row_echelon_form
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
            reduced_row_echelon_form: None,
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
        let rows = self.get_or_make_reduced_row_echelon_form()?;

        Ok(get_coordinate(&rows, "SHOVEL")?)
    }

    fn part_2(&mut self) -> Result<String> {
        let rows = self.get_or_make_reduced_row_echelon_form()?;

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
}
