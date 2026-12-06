//! The day 6 solver.

use z3::ast::Int;

use super::{InputFileError, Result};
use std::collections::{HashMap, HashSet, VecDeque};
use std::io::BufRead;

fn bfs(graph: &HashMap<i32, HashSet<i32>>, source: i32, destination: i32) -> i32 {
    let mut queue = VecDeque::from([source]);
    let mut depth = 0;
    let mut seen = HashSet::new();
    while !queue.is_empty() {
        depth += 1;
        for _ in 0..queue.len() {
            let node = queue.pop_front().unwrap();
            for &child in &graph[&node] {
                if !seen.insert(child) {
                    continue;
                }

                if child == destination {
                    return depth;
                }

                queue.push_back(child);
            }
        }
    }

    unreachable!()
}

fn int_abs(x: &Int) -> Int {
    let zero = Int::from_i64(0);
    x.ge(&zero).ite(x, &x.unary_minus())
}

/// Day 6 solver.
pub struct Solver;

impl super::Solver for Solver {
    fn day() -> u8 {
        6
    }

    fn part_1<R: BufRead>(reader: &mut R) -> Result<String> {
        let mut graph = HashMap::<i32, HashSet<i32>>::new();

        for line in reader.lines() {
            let line = line.map_err(InputFileError::from)?;
            if line.is_empty() {
                continue;
            }

            let tokens = line.split("-").collect::<Vec<_>>();
            let node = tokens[0].parse::<i32>().map_err(InputFileError::from)?;

            for child_node in tokens[1].split(",") {
                let child_node = child_node.parse::<i32>().map_err(InputFileError::from)?;
                graph.entry(node).or_default().insert(child_node);
                graph.entry(child_node).or_default().insert(node);
            }
        }

        let min_count = dbg!(graph.values().map(|x| x.len()).min().unwrap());
        let mut queue = graph
            .iter()
            .filter(|(_, next_nodes)| next_nodes.len() == min_count)
            .map(|(i, _)| i)
            .copied()
            .collect::<VecDeque<_>>();

        let mut visited = HashSet::new();
        for &node in &queue {
            visited.insert(node);
        }

        while queue.len() > 1 {
            for _ in 0..queue.len() {
                let node = queue.pop_front().unwrap();
                for &child_node in &graph[&node] {
                    if !visited.insert(child_node) {
                        continue;
                    }

                    queue.push_back(child_node);
                }
            }
        }

        Ok(queue[0].to_string())
    }

    fn part_2<R: BufRead>(reader: &mut R) -> Result<String> {
        let mut graph = HashMap::<i32, HashSet<i32>>::new();

        for line in reader.lines() {
            let line = line.map_err(InputFileError::from)?;
            if line.is_empty() {
                continue;
            }

            let tokens = line.split("-").collect::<Vec<_>>();
            let node = tokens[0].parse::<i32>().map_err(InputFileError::from)?;

            for child_node in tokens[1].split(",") {
                let child_node = child_node.parse::<i32>().map_err(InputFileError::from)?;
                graph.entry(node).or_default().insert(child_node);
                graph.entry(child_node).or_default().insert(node);
            }
        }

        let x_1 = Int::fresh_const("x_1");
        let x_2 = Int::fresh_const("x_2");
        let x_3 = Int::fresh_const("x_3");
        let y_1 = Int::fresh_const("y_1");
        let y_2 = Int::fresh_const("y_2");
        let y_3 = Int::fresh_const("y_3");
        let from_1_steps = dbg!(bfs(&graph, 1, 2026));
        let from_2_steps = dbg!(bfs(&graph, 2, 2026));
        let from_3_steps = dbg!(bfs(&graph, 3, 2026));
        let x = Int::fresh_const("x");
        let y = Int::fresh_const("y");

        let solver = z3::Solver::new();
        solver.assert((&x_1 + 47).eq(&x));
        solver.assert((&x_2 + 29).eq(&x));
        solver.assert((&x_3 + 56).eq(&x));
        solver.assert((&y_1 + 30).eq(&y));
        solver.assert((&y_2 + 59).eq(&y));
        solver.assert((&y_3 + 35).eq(&y));
        solver.assert((int_abs(&x_1) + int_abs(&y_1)).eq(from_1_steps));
        solver.assert((int_abs(&x_2) + int_abs(&y_2)).eq(from_2_steps));
        solver.assert((int_abs(&x_3) + int_abs(&y_3)).eq(from_3_steps));

        for solution in solver.solutions([x, y], false).take(100) {
            println!("{:?}", solution)
        }

        Ok(String::new())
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
            7-8
            6-9,8
            1-4,6
            5-7,6,2
            9-2,4
            3-1
            8-3
        "),
        "6"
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
    //     35332647,
    // )]
    // fn test_part_2(#[case] input: &str, #[case] expected: i32) {
    //     let mut reader = io::Cursor::new(input);

    //     let result = Solver::part_2(&mut reader).expect("Solver should not fail.");
    //     assert_eq!(expected, result);
    // }
}
