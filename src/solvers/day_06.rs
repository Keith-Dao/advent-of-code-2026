//! The day 6 solver.

use super::{InputFileError, Result};
use std::collections::{HashMap, HashSet, VecDeque};
use std::io::BufRead;

fn get_all_point_distances(graph: &HashMap<i32, HashSet<i32>>, source: i32) -> HashMap<i32, i32> {
    let mut result = HashMap::with_capacity(graph.len());
    result.insert(source, 0);

    let mut queue = VecDeque::from([source]);
    let mut depth = 0;
    while !queue.is_empty() {
        depth += 1;
        for _ in 0..queue.len() {
            let node = queue.pop_front().unwrap();
            for &child in &graph[&node] {
                if result.contains_key(&child) {
                    continue;
                }

                result.insert(child, depth);
                queue.push_back(child);
            }
        }
    }

    result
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

        let num_points = graph.len();
        let side_length = num_points.isqrt();

        let corners = graph
            .iter()
            .filter(|(_, nodes)| nodes.len() == 2)
            .map(|(i, _)| *i)
            .collect::<Vec<_>>();

        let corner_1 = corners[0];
        let distance_from_corner_1 = get_all_point_distances(&graph, corner_1);
        let corner_2 = corners
            .into_iter()
            .filter(|i| distance_from_corner_1[i] == side_length as i32 - 1)
            .next()
            .unwrap();
        let distances_from_corner_2 = get_all_point_distances(&graph, corner_2);

        let anchors = [(47, 30), (29, 59), (56, 35)];

        let get_relative_coordinate = |i| {
            let new_x = (side_length as i32 - 1 + distance_from_corner_1[&i]
                - distances_from_corner_2[&i])
                / 2;
            let new_y = distance_from_corner_1[&i] - new_x;
            (new_x, new_y)
        };

        let relative_coordinates = (1..=3).map(get_relative_coordinate).collect::<Vec<_>>();

        let transformations: [fn((i32, i32)) -> (i32, i32); 8] = [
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
                let (x, y) = transformation(get_relative_coordinate(2026));
                let result_x = x - d_x;
                let result_y = y - d_y;

                return Ok(format!("{},{}", result_x, result_y));
            }
        }

        panic!("Invalid input");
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
