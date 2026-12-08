//! The day 6 solver.

use super::{InputFileError, InputFileResult, Result};
use std::collections::VecDeque;
use std::io::{BufRead, Seek, SeekFrom};
use std::ops::Index;

/// The node degrees for a corner.
const CORNER_DEGREES: usize = 2;

/// The node degree.
const MAX_DEGREES: usize = 4;

/// The maximum node in the input.
const MAX_NODE: usize = 2026;

/// A bidirectional graph that can hold node ids up till and including [`MAX_NODE`].
struct BidirectionalGraph {
    edges: [usize; (MAX_NODE + 1) * MAX_DEGREES],
    degrees: [usize; MAX_NODE + 1],
    node_count: usize,
}

impl BidirectionalGraph {
    /// Creates a new bidirectional graph.
    fn new() -> Self {
        Self {
            edges: [0; _],
            degrees: [0; _],
            node_count: 0,
        }
    }

    /// The number of nodes in the graph.
    fn len(&self) -> usize {
        self.node_count
    }

    /// Inserts a bi-directional edge along node_a and node_b.
    fn insert(&mut self, node_a: usize, node_b: usize) {
        let mut insert = |source, destination| {
            if self.degrees[source] == 0 {
                self.node_count += 1;
            }
            let insert_index = source * MAX_DEGREES + self.degrees[source];
            self.edges[insert_index] = destination;
            self.degrees[source] += 1;
        };

        insert(node_a, node_b);
        insert(node_b, node_a);
    }

    fn iter(&self) -> impl Iterator<Item = (usize, &[usize])> {
        (0..self.degrees.len())
            .filter(|i| self.degrees[*i] != 0)
            .map(|i| (i, &self[i]))
    }
}

impl Index<usize> for BidirectionalGraph {
    type Output = [usize];

    fn index(&self, index: usize) -> &Self::Output {
        let start_index = index * MAX_DEGREES;
        let offset = self.degrees[index];
        &self.edges[start_index..start_index + offset]
    }
}

/// Make graph from the input.
///
/// Errors:
///
/// Returns `Err` if :
/// - The file does not exist or could not be read.
/// - The node values could not parsed into a number.
fn make_graph<R: BufRead>(reader: &mut R) -> InputFileResult<BidirectionalGraph> {
    let mut graph = BidirectionalGraph::new();

    let mut buffer = String::with_capacity(100);
    while reader.read_line(&mut buffer)? > 0 {
        let line = buffer.trim_end();
        if line.is_empty() {
            buffer.clear();
            continue;
        }

        let Some((node, next_nodes)) = line.split_once("-") else {
            Err("Input should have exactly one '-'.")?
        };

        let node = node.parse()?;
        for next_node in next_nodes.split(",") {
            let next_node = next_node.parse()?;
            graph.insert(node, next_node);
        }

        buffer.clear();
    }

    Ok(graph)
}

/// A generic solution to part 2 that allows anchors and target nodes to be passed.
///
/// The is used as the test example requires separate anchor and target node values.
fn generic_solve_part_2(
    graph: &BidirectionalGraph,
    anchor_absolute_coordinates: [(i32, i32); 3],
    target_node: usize,
) -> Result<String> {
    let num_points = graph.len();
    let side_length = num_points.isqrt() as i32;

    let mut corner_1 = 0;
    let mut corner_2 = 0;
    let mut is_corner = [false; MAX_NODE + 1];
    for corner in graph
        .iter()
        .filter(|(_, nodes)| nodes.len() == CORNER_DEGREES)
        .map(|(i, _)| i)
    {
        is_corner[corner] = true;
        corner_1 = corner;
    }

    let mut corner_1_to_anchors = [0; 3];
    let mut corner_1_to_target = 0;
    let mut depth = 0;
    let mut anchors_reached = 0;

    let mut queue = VecDeque::with_capacity(MAX_NODE);
    queue.push_back(corner_1);
    let mut seen_by = [0; MAX_NODE + 1];
    seen_by[corner_1] = 1;
    while !queue.is_empty() && (anchors_reached < 3 || corner_2 == 0 || corner_1_to_target == 0) {
        depth += 1;
        for _ in 0..queue.len() {
            let node = queue.pop_front().expect("Queue is not empty.");

            for &next_node in &graph[node] {
                if seen_by[next_node] == 1 {
                    continue;
                }
                seen_by[next_node] = 1;

                if 1 <= next_node && next_node <= 3 {
                    corner_1_to_anchors[next_node as usize - 1] = depth;
                    anchors_reached += 1;
                }

                if next_node == target_node {
                    corner_1_to_target = depth;
                }

                if corner_2 == 0 && is_corner[next_node] {
                    corner_2 = next_node;
                }

                queue.push_back(next_node);
            }
        }
    }

    let mut corner_2_to_anchors = [0; 3];
    let mut corner_2_to_target = 0;
    let mut depth = 0;
    let mut anchors_reached = 0;

    queue.clear();
    queue.push_back(corner_2);
    seen_by[corner_2] = 2;
    while !queue.is_empty() && (anchors_reached < 3 || corner_2_to_target == 0) {
        depth += 1;
        for _ in 0..queue.len() {
            let node = queue.pop_front().expect("Queue is not empty.");

            for &next_node in &graph[node] {
                if seen_by[next_node] == 2 {
                    continue;
                }
                seen_by[next_node] = 2;

                if 1 <= next_node && next_node <= 3 {
                    corner_2_to_anchors[next_node - 1] = depth;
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

    let anchor_relative_coordinates = (1..=3)
        .map(|node| {
            get_relative_coordinate(corner_1_to_anchors[node - 1], corner_2_to_anchors[node - 1])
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

    for transform in transformations {
        let (x, y) = anchor_absolute_coordinates[0];
        let (relative_x, relative_y) = transform(anchor_relative_coordinates[0]);
        let abs_to_rel_x = relative_x - x;
        let abs_to_rel_y = relative_y - y;

        if anchor_absolute_coordinates
            .iter()
            .zip(anchor_relative_coordinates.iter())
            .skip(1)
            .all(|(&(x, y), relative_coords)| {
                let relative_coords = transform(*relative_coords);
                (x + abs_to_rel_x, y + abs_to_rel_y) == relative_coords
            })
        {
            let (x, y) = transform(get_relative_coordinate(
                corner_1_to_target,
                corner_2_to_target,
            ));

            return Ok(format!("{},{}", x - abs_to_rel_x, y - abs_to_rel_y));
        }
    }

    Err(InputFileError::from("Unsolvable input."))?
}

/// Day 6 solver.
pub struct Solver<R> {
    reader: R,
    graph: Option<BidirectionalGraph>,
}

impl<R> Solver<R>
where
    R: BufRead,
{
    /// Gets the input graph or makes it if it hasn't been created.
    ///
    /// Errors:
    ///
    /// See [`make_graph`].
    fn get_or_make_graph(&mut self) -> InputFileResult<&BidirectionalGraph> {
        if self.graph.is_none() {
            self.graph = Some(make_graph(&mut self.reader)?);
        }

        Ok(self.graph.as_ref().expect("Missing has already occurred."))
    }
}

impl<R> super::Solver<R> for Solver<R>
where
    R: BufRead + Seek,
{
    fn new(reader: R) -> Self {
        Self {
            reader,
            graph: None,
        }
    }

    fn reset_reader(&mut self) -> InputFileResult<()> {
        self.reader.seek(SeekFrom::Start(0))?;

        Ok(())
    }

    fn day() -> u8 {
        6
    }

    fn part_1(&mut self) -> Result<String> {
        let graph = self.get_or_make_graph()?;

        let mut queue = VecDeque::with_capacity(MAX_NODE);
        let mut visited = [false; MAX_NODE + 1];
        for node in graph
            .iter()
            .filter(|(_, next_nodes)| next_nodes.len() == CORNER_DEGREES)
            .map(|(i, _)| i)
        {
            visited[node] = true;
            queue.push_back(node);
        }

        while queue.len() > 1 {
            for _ in 0..queue.len() {
                let node = queue.pop_front().unwrap();
                for &child_node in &graph[node] {
                    if visited[child_node] {
                        continue;
                    }
                    visited[child_node] = true;

                    queue.push_back(child_node);
                }
            }
        }

        Ok(queue[0].to_string())
    }

    fn part_2(&mut self) -> Result<String> {
        let graph = self.get_or_make_graph()?;

        let anchors = [(47, 30), (29, 59), (56, 35)];
        generic_solve_part_2(&graph, anchors, 2026)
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
        let reader = io::Cursor::new(input);
        let mut solver = Solver::new(reader);

        let result = solver.part_1().expect("Solver should not fail.");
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

        let result = generic_solve_part_2(&graph, [(11, 20), (10, 22), (12, 20)], 7)
            .expect("Solver should not fail.");
        assert_eq!(expected, result);
    }
}
