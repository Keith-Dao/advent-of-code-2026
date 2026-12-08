//! The day 7 solver.

use super::{InputFileError, InputFileResult, Result};
use std::collections::HashMap;
use std::io::{BufRead, Seek, SeekFrom};
use std::ops::{Add, Div, DivAssign, Mul, Neg, Sub, SubAssign};

/// A complex number.
#[derive(Clone, Copy)]
struct ComplexNumber {
    real: f32,
    img: f32,
}

impl ComplexNumber {
    /// Creates a new complex number.
    fn new(real: f32, img: f32) -> Self {
        Self { real, img }
    }

    /// Gets the squared magnitude of the complex number.
    fn magnitude_squared(&self) -> f32 {
        self.real.powi(2) + self.img.powi(2)
    }

    /// Gets the conjugate of the complex number.
    fn conjugate(&self) -> Self {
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

fn gaussian_elimination(
    target_row: &mut HashMap<String, ComplexNumber>,
    pivot_row: &HashMap<String, ComplexNumber>,
    pivot_point: &String,
) {
    if let Some(&f) = target_row.get(pivot_point)
        && f.magnitude_squared() > 1e-9
    {
        for (key, &value) in pivot_row {
            *target_row.entry(key.to_string()).or_default() -= f * value;
        }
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

/// Day 7 solver.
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
        7
    }

    fn part_1(&mut self) -> Result<String> {
        let mut rows = HashMap::new();

        for line in self.reader.by_ref().lines() {
            let line = line.map_err(InputFileError::from)?;
            if line.is_empty() {
                continue;
            }

            let mut row = match line.split_whitespace().collect::<Vec<_>>().as_slice() {
                [symbol, _, "at", coords] => HashMap::from([
                    (symbol.to_string(), ComplexNumber::new(1.0, 0.0)),
                    (String::new(), extract_coordinates(coords)?),
                ]),
                [symbol, _, delta, _, node] => HashMap::from([
                    (symbol.to_string(), ComplexNumber::new(1.0, 0.0)),
                    (node.to_string(), ComplexNumber::new(-1.0, 0.0)),
                    (String::new(), extract_coordinates(delta)?),
                ]),
                [symbol, _, "between", node_a, _, node_b] => HashMap::from([
                    (symbol.to_string(), ComplexNumber::new(1.0, 0.0)),
                    (node_a.to_string(), ComplexNumber::new(-0.5, 0.0)),
                    (node_b.to_string(), ComplexNumber::new(-0.5, 0.0)),
                    (String::new(), ComplexNumber::new(0.0, 0.0)),
                ]),
                _ => Err(InputFileError::from(
                    format!("Invalid input line: {}", line).as_str(),
                ))?,
            };

            for (pivot_point, pivot_row) in &rows {
                gaussian_elimination(&mut row, pivot_row, pivot_point);
            }

            if let Some(pivot_point) = row
                .iter()
                .filter(|(symbol, location)| {
                    !symbol.is_empty() && location.magnitude_squared() > 1e-9
                })
                .map(|(symbol, _)| symbol.clone())
                .next()
            {
                let c = row[&pivot_point];
                for value in row.values_mut() {
                    *value /= c;
                }

                for target_row in rows.values_mut() {
                    gaussian_elimination(target_row, &row, &pivot_point);
                }

                rows.insert(pivot_point, row);
            }
        }

        let result = rows["SHOVEL"][&String::new()];

        return Ok(format!("{},{}", result.real.trunc(), result.img.trunc()));
    }

    fn part_2(&mut self) -> Result<String> {
        let mut rows = HashMap::new();

        for line in self.reader.by_ref().lines() {
            let line = line.map_err(InputFileError::from)?;
            if line.is_empty() {
                continue;
            }

            let mut row = match line.split_whitespace().collect::<Vec<_>>().as_slice() {
                [symbol, _, "at", coords] => HashMap::from([
                    (symbol.to_string(), ComplexNumber::new(1.0, 0.0)),
                    (String::new(), extract_coordinates(coords)?),
                ]),
                [symbol, _, delta, _, node] => HashMap::from([
                    (symbol.to_string(), ComplexNumber::new(1.0, 0.0)),
                    (node.to_string(), ComplexNumber::new(-1.0, 0.0)),
                    (String::new(), extract_coordinates(delta)?),
                ]),
                [symbol, _, "between", node_a, _, node_b] => HashMap::from([
                    (symbol.to_string(), ComplexNumber::new(1.0, 0.0)),
                    (node_a.to_string(), ComplexNumber::new(-0.5, 0.0)),
                    (node_b.to_string(), ComplexNumber::new(-0.5, 0.0)),
                    (String::new(), ComplexNumber::new(0.0, 0.0)),
                ]),
                _ => Err(InputFileError::from(
                    format!("Invalid input line: {}", line).as_str(),
                ))?,
            };

            for (pivot_point, pivot_row) in &rows {
                gaussian_elimination(&mut row, pivot_row, pivot_point);
            }

            if let Some(pivot_point) = row
                .iter()
                .filter(|(symbol, location)| {
                    !symbol.is_empty() && location.magnitude_squared() > 1e-9
                })
                .map(|(symbol, _)| symbol.clone())
                .next()
            {
                let c = row[&pivot_point];
                for value in row.values_mut() {
                    *value /= c;
                }

                for target_row in rows.values_mut() {
                    gaussian_elimination(target_row, &row, &pivot_point);
                }

                rows.insert(pivot_point, row);
            }
        }

        let result = rows["X"][&String::new()];

        return Ok(format!("{},{}", result.real.trunc(), result.img.trunc()));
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
