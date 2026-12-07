//! The day 7 solver.

use super::{InputFileError, InputFileResult, Result};
use std::collections::{HashMap, HashSet};
use std::io::BufRead;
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

    /// Gets the magnitude of the complex number.
    fn abs(&self) -> f32 {
        (self.real.powi(2) + self.img.powi(2)).sqrt()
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
        && f.abs() > 1e-9
    {
        for (key, &value) in pivot_row {
            *target_row.entry(key.to_string()).or_default() -= f * value;
        }
    }
}

/// Extracts the coordinates from a string.
fn extract_coordinates(coords: &str) -> InputFileResult<[i32; 2]> {
    let parts = coords
        .split(",")
        .map(|x| x.parse().map_err(InputFileError::from))
        .collect::<InputFileResult<Vec<i32>>>()?;

    parts.try_into().map_err(|_| {
        InputFileError::InvalidInput(format!("Could not extract coords from: {}", coords))
    })
}

/// Day 7 solver.
pub struct Solver;

impl super::Solver for Solver {
    fn day() -> u8 {
        7
    }

    fn part_1<R: BufRead>(reader: &mut R) -> Result<String> {
        let mut known_locations = HashMap::new();
        let mut relative_to = HashMap::new();
        let mut between = HashMap::new();
        let mut unknown = HashSet::new();

        for line in reader.lines() {
            let line = line.map_err(InputFileError::from)?;
            if line.is_empty() {
                continue;
            }

            match line.split_whitespace().collect::<Vec<_>>().as_slice() {
                [symbol, _, "at", coords] => {
                    let [x, y] = extract_coordinates(coords)?;

                    known_locations.insert(symbol.to_string(), (x, y));
                }
                [symbol, _, delta, _, node] => {
                    let [x, y] = extract_coordinates(delta)?;

                    relative_to.insert(symbol.to_string(), (node.to_string(), (x, y)));
                    unknown.insert(symbol.to_string());
                }
                [symbol, _, "between", node_a, _, node_b] => {
                    between.insert(symbol.to_string(), (node_a.to_string(), node_b.to_string()));
                    unknown.insert(symbol.to_string());
                }
                _ => Err(InputFileError::from(
                    format!("Invalid input line: {}", line).as_str(),
                ))?,
            };
        }

        let mut known_now = Vec::with_capacity(unknown.len());
        while unknown.contains("SHOVEL") {
            for symbol in &unknown {
                if let Some((node_a, node_b)) = between.get(symbol) {
                    if let (Some((x_a, y_a)), Some((x_b, y_b))) =
                        (known_locations.get(node_a), known_locations.get(node_b))
                    {
                        let x = (x_a + x_b) / 2;
                        let y = (y_a + y_b) / 2;
                        known_locations.insert(symbol.clone(), (x, y));
                        known_now.push(symbol.clone());
                    } else {
                        continue;
                    }
                } else if let Some((node, (d_x, d_y))) = relative_to.get(symbol) {
                    if let Some((node_x, node_y)) = known_locations.get(node) {
                        let x = node_x + d_x;
                        let y = node_y + d_y;
                        known_locations.insert(symbol.clone(), (x, y));
                        known_now.push(symbol.clone());
                    } else {
                        continue;
                    }
                } else {
                    panic!("Invalid state.");
                }
            }

            for symbol in &known_now {
                unknown.remove(symbol);
            }
            known_now.clear();
        }

        Ok(format!(
            "{},{}",
            known_locations["SHOVEL"].0, known_locations["SHOVEL"].1
        ))
    }

    fn part_2<R: BufRead>(reader: &mut R) -> Result<String> {
        let mut rows = HashMap::new();

        for line in reader.lines() {
            let line = line.map_err(InputFileError::from)?;
            if line.is_empty() {
                continue;
            }

            let mut row = match line.split_whitespace().collect::<Vec<_>>().as_slice() {
                [symbol, _, "at", coords] => {
                    let [x, y] = extract_coordinates(coords)?;

                    let mut row = HashMap::new();
                    row.insert(symbol.to_string(), ComplexNumber::new(1.0, 0.0));
                    row.insert(String::new(), ComplexNumber::new(x as _, y as _));
                    row
                }
                [symbol, _, delta, _, node] => {
                    let [d_x, d_y] = extract_coordinates(delta)?;

                    let mut row = HashMap::new();
                    row.insert(symbol.to_string(), ComplexNumber::new(1.0, 0.0));
                    row.insert(node.to_string(), ComplexNumber::new(-1.0, 0.0));
                    row.insert(String::new(), ComplexNumber::new(d_x as _, d_y as _));
                    row
                }
                [symbol, _, "between", node_a, _, node_b] => {
                    let mut row = HashMap::new();
                    row.insert(symbol.to_string(), ComplexNumber::new(1.0, 0.0));
                    row.insert(node_a.to_string(), ComplexNumber::new(-0.5, 0.0));
                    row.insert(node_b.to_string(), ComplexNumber::new(-0.5, 0.0));
                    row.insert(String::new(), ComplexNumber::new(0.0, 0.0));
                    row
                }
                _ => Err(InputFileError::from(
                    format!("Invalid input line: {}", line).as_str(),
                ))?,
            };

            for (pivot_point, pivot_row) in &rows {
                gaussian_elimination(&mut row, pivot_row, pivot_point);
            }

            if let Some(pivot_point) = row
                .iter()
                .filter(|(symbol, location)| !symbol.is_empty() && location.abs() > 1e-9)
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
        let mut reader = io::Cursor::new(input);

        let result = Solver::part_1(&mut reader).expect("Solver should not fail.");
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
