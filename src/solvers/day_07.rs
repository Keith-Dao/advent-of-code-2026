//! The day 7 solver.

use z3::ast::Real;

use super::{InputFileError, Result};
use std::collections::{HashMap, HashSet};
use std::io::BufRead;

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

            if line.contains("is at") {
                let [symbol, location] = line
                    .split(" is at ")
                    .collect::<Vec<_>>()
                    .try_into()
                    .unwrap();

                let [x, y] = location.split(",").collect::<Vec<_>>().try_into().unwrap();
                let x = x.parse::<i32>().map_err(InputFileError::from)?;
                let y = y.parse::<i32>().map_err(InputFileError::from)?;

                known_locations.insert(symbol.to_string(), (x, y));
            } else if line.contains("is between") {
                let [symbol, nodes] = line
                    .split(" is between ")
                    .collect::<Vec<_>>()
                    .try_into()
                    .unwrap();

                let [node_a, node_b] = nodes.split(" and ").collect::<Vec<_>>().try_into().unwrap();
                between.insert(symbol.to_string(), (node_a.to_string(), node_b.to_string()));
                unknown.insert(symbol.to_string());
            } else {
                let [symbol, tokens] = line.split(" is ").collect::<Vec<_>>().try_into().unwrap();

                let [delta, node] = tokens
                    .split(" from ")
                    .collect::<Vec<_>>()
                    .try_into()
                    .unwrap();

                let [x, y] = delta.split(",").collect::<Vec<_>>().try_into().unwrap();
                let x = x.parse::<i32>().map_err(InputFileError::from)?;
                let y = y.parse::<i32>().map_err(InputFileError::from)?;

                relative_to.insert(symbol.to_string(), (node.to_string(), (x, y)));
                unknown.insert(symbol.to_string());
            }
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
        let mut variables = HashMap::new();

        let solver = z3::Solver::new();

        for line in reader.lines() {
            let line = line.map_err(InputFileError::from)?;
            if line.is_empty() {
                continue;
            }

            if line.contains("is at") {
                let [symbol, location] = line
                    .split(" is at ")
                    .collect::<Vec<_>>()
                    .try_into()
                    .unwrap();

                let [x, y] = location.split(",").collect::<Vec<_>>().try_into().unwrap();
                let x = x.parse::<i32>().map_err(InputFileError::from)?;
                let y = y.parse::<i32>().map_err(InputFileError::from)?;

                if !variables.contains_key(&symbol.to_string()) {
                    variables.insert(
                        symbol.to_string(),
                        (
                            Real::fresh_const(format!("{}_x", symbol).as_str()),
                            Real::fresh_const(format!("{}_y", symbol).as_str()),
                        ),
                    );
                }

                let (x_, y_) = variables.get(&symbol.to_string()).unwrap();

                solver.assert(x_.eq(Real::from_rational(x as _, 1)));
                solver.assert(y_.eq(Real::from_rational(y as _, 1)));
            } else if line.contains("is between") {
                let [symbol, nodes] = line
                    .split(" is between ")
                    .collect::<Vec<_>>()
                    .try_into()
                    .unwrap();

                let [node_a, node_b] = nodes.split(" and ").collect::<Vec<_>>().try_into().unwrap();

                if !variables.contains_key(&symbol.to_string()) {
                    variables.insert(
                        symbol.to_string(),
                        (
                            Real::fresh_const(format!("{}_x", symbol).as_str()),
                            Real::fresh_const(format!("{}_y", symbol).as_str()),
                        ),
                    );
                }
                if !variables.contains_key(&node_a.to_string()) {
                    variables.insert(
                        node_a.to_string(),
                        (
                            Real::fresh_const(format!("{}_x", node_a).as_str()),
                            Real::fresh_const(format!("{}_y", node_a).as_str()),
                        ),
                    );
                }
                if !variables.contains_key(&node_b.to_string()) {
                    variables.insert(
                        node_b.to_string(),
                        (
                            Real::fresh_const(format!("{}_x", node_b).as_str()),
                            Real::fresh_const(format!("{}_y", node_b).as_str()),
                        ),
                    );
                }

                let (x_, y_) = variables.get(&symbol.to_string()).unwrap();
                let (x_a, y_a) = variables.get(&node_a.to_string()).unwrap();
                let (x_b, y_b) = variables.get(&node_b.to_string()).unwrap();

                solver.assert(((x_a + x_b) / Real::from_rational(2, 1)).eq(x_));
                solver.assert(((y_a + y_b) / Real::from_rational(2, 1)).eq(y_));
            } else {
                let [symbol, tokens] = line.split(" is ").collect::<Vec<_>>().try_into().unwrap();

                let [delta, node] = tokens
                    .split(" from ")
                    .collect::<Vec<_>>()
                    .try_into()
                    .unwrap();

                let [x, y] = delta.split(",").collect::<Vec<_>>().try_into().unwrap();
                let d_x = x.parse::<i32>().map_err(InputFileError::from)? as f32;
                let d_y = y.parse::<i32>().map_err(InputFileError::from)? as f32;

                if !variables.contains_key(&symbol.to_string()) {
                    variables.insert(
                        symbol.to_string(),
                        (
                            Real::fresh_const(format!("{}_x", symbol).as_str()),
                            Real::fresh_const(format!("{}_y", symbol).as_str()),
                        ),
                    );
                }
                if !variables.contains_key(&node.to_string()) {
                    variables.insert(
                        node.to_string(),
                        (
                            Real::fresh_const(format!("{}_x", node).as_str()),
                            Real::fresh_const(format!("{}_y", node).as_str()),
                        ),
                    );
                }

                let (x_, y_) = variables.get(&symbol.to_string()).unwrap();
                let (x_a, y_a) = variables.get(&node.to_string()).unwrap();
                solver.assert((x_a + Real::from_rational(d_x as _, 1)).eq(x_));
                solver.assert((y_a + Real::from_rational(d_y as _, 1)).eq(y_));
            }
        }

        let (x, y) = &variables["X"];

        let [x_res, y_res] = solver.check_and_get_model([x, y], true).unwrap();
        let (x, _) = x_res.as_rational().unwrap();
        let (y, _) = y_res.as_rational().unwrap();
        return Ok(format!("{},{}", x, y));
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
