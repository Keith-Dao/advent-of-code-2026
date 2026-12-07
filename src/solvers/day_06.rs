//! The day 6 solver.

use super::{InputFileError, InputFileResult, Result};
use std::collections::{HashMap, HashSet, VecDeque};
use std::io::BufRead;

/// The node degrees for a corner.
const CORNER_DEGREES: usize = 2;

/// Make graph from the input.
fn make_graph<R: BufRead>(reader: &mut R) -> InputFileResult<HashMap<i32, Vec<i32>>> {
    let mut graph = HashMap::<i32, Vec<i32>>::new();
    for line in reader.lines() {
        let line = line?;
        if line.is_empty() {
            continue;
        }

        let [node, child_nodes] = line
            .split("-")
            .collect::<Vec<_>>()
            .try_into()
            .expect("Input should have exactly one '-'.");

        let node = node.parse()?;
        for child_node in child_nodes.split(",") {
            let child_node = child_node.parse()?;
            graph.entry(node).or_default().push(child_node);
            graph.entry(child_node).or_default().push(node);
        }
    }

    Ok(graph)
}

fn solve_part_2(
    graph: &HashMap<i32, Vec<i32>>,
    anchors: [(i32, i32); 3],
    target_node: i32,
) -> Result<String> {
    let num_points = graph.len();
    let side_length = num_points.isqrt() as i32;

    let corners = graph
        .iter()
        .filter(|(_, nodes)| nodes.len() == CORNER_DEGREES)
        .map(|(i, _)| *i)
        .collect::<Vec<_>>();

    let corner_1 = corners[0];
    let mut corner_2 = 0;

    let mut queue = VecDeque::from([corner_1]);
    let mut corner_1_to_anchors = [0; 3];
    let mut corner_1_to_target = 0;
    let mut depth = 0;
    let mut anchors_reached = 0;
    let mut seen = HashSet::with_capacity(graph.len());
    seen.insert(corner_1);
    while !queue.is_empty() && (anchors_reached < 3 || corner_2 == 0 || corner_1_to_target == 0) {
        depth += 1;
        for _ in 0..queue.len() {
            let node = queue.pop_front().expect("Queue is not empty.");

            for &next_node in &graph[&node] {
                if !seen.insert(next_node) {
                    continue;
                }

                if 1 <= next_node && next_node <= 3 {
                    corner_1_to_anchors[next_node as usize - 1] = depth;
                    anchors_reached += 1;
                }

                if next_node == target_node {
                    corner_1_to_target = depth;
                }

                if corner_2 == 0 && corners.contains(&next_node) {
                    corner_2 = next_node;
                }

                queue.push_back(next_node);
            }
        }
    }

    let mut queue = VecDeque::from([corner_2]);
    let mut corner_2_to_anchors = [0; 3];
    let mut corner_2_to_target = 0;
    let mut depth = 0;
    let mut anchors_reached = 0;
    let mut seen = HashSet::with_capacity(graph.len());
    seen.insert(corner_2);
    while !queue.is_empty() && (anchors_reached < 3 || corner_2_to_target == 0) {
        depth += 1;
        for _ in 0..queue.len() {
            let node = queue.pop_front().expect("Queue is not empty.");

            for &next_node in &graph[&node] {
                if !seen.insert(next_node) {
                    continue;
                }

                if 1 <= next_node && next_node <= 3 {
                    corner_2_to_anchors[next_node as usize - 1] = depth;
                    anchors_reached += 1;
                }

                if next_node == target_node {
                    corner_2_to_target = depth;
                }

                queue.push_back(next_node);
            }
        }
    }

    let get_relative_coordinate = |distance_from_corner_1, distance_from_corner_2| {
        let new_x = (side_length - 1 + distance_from_corner_1 - distance_from_corner_2) / 2;
        let new_y = distance_from_corner_1 - new_x;
        (new_x, new_y)
    };

    let relative_coordinates = (1..=3)
        .map(|node| {
            get_relative_coordinate(
                corner_1_to_anchors[node as usize - 1],
                corner_2_to_anchors[node as usize - 1],
            )
        })
        .collect::<Vec<_>>();

    let transformations = [
        |(x, y)| (x, y),
        |(x, y)| (x, -y),
        |(x, y)| (-x, y),
        |(x, y)| (-x, -y),
        |(x, y)| (y, x),
        |(x, y)| (-y, x),
        |(x, y)| (y, -x),
        |(x, y)| (-y, -x),
    ];

    for transformation in transformations {
        let (x, y) = anchors[0];
        let (new_x, new_y) = transformation(relative_coordinates[0]);
        let d_x = new_x - x;
        let d_y = new_y - y;

        if anchors.iter().zip(relative_coordinates.iter()).skip(1).all(
            |(abs_coords, relative_coords)| {
                let relative_coords = transformation(*relative_coords);
                (abs_coords.0 + d_x, abs_coords.1 + d_y) == relative_coords
            },
        ) {
            let (x, y) = transformation(get_relative_coordinate(
                corner_1_to_target,
                corner_2_to_target,
            ));
            let result_x = x - d_x;
            let result_y = y - d_y;

            return Ok(format!("{},{}", result_x, result_y));
        }
    }

    Err(InputFileError::from("Unsolvable input."))?
}

/// Day 6 solver.
pub struct Solver;

impl super::Solver for Solver {
    fn day() -> u8 {
        6
    }

    fn part_1<R: BufRead>(reader: &mut R) -> Result<String> {
        let graph = make_graph(reader)?;

        let mut queue = graph
            .iter()
            .filter(|(_, next_nodes)| next_nodes.len() == CORNER_DEGREES)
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
        let graph = make_graph(reader)?;

        let anchors = [(47, 30), (29, 59), (56, 35)];
        solve_part_2(&graph, anchors, 2026)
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
        "12,22",
    )]
    fn test_part_2(#[case] input: &str, #[case] expected: &str) {
        let mut reader = io::Cursor::new(input);
        let graph = make_graph(&mut reader).expect("Graph should be valid.");

        let result = solve_part_2(&graph, [(11, 20), (10, 22), (12, 20)], 7)
            .expect("Solver should not fail.");
        assert_eq!(expected, result);
    }
}
