//! The day 9 solver.

use super::{InputFileError, InputFileResult, Result};
use std::collections::VecDeque;
use std::io::{BufRead, Seek, SeekFrom};
use std::ops::BitOr;

/// A single direction.
#[derive(Clone, Copy)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    /// Get the coordinate change for a mask with one direction.
    fn get_coordinate_change(&self) -> (isize, isize) {
        match *self {
            Self::Up => (-1, 0),
            Self::Down => (1, 0),
            Self::Left => (0, -1),
            Self::Right => (0, 1),
        }
    }

    /// Gets the opposite direction of a single direction.
    fn get_opposite_direction(&self) -> Self {
        match *self {
            Self::Up => Self::Down,
            Self::Down => Self::Up,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }

    /// Applies a single direction to a coordinate to get the new coordinate.
    fn apply_to_coordinate(&self, coordinate: (isize, isize)) -> (isize, isize) {
        let coordinate_change = self.get_coordinate_change();
        (
            coordinate.0 + coordinate_change.0,
            coordinate.1 + coordinate_change.1,
        )
    }

    /// Apply the direction to a flattened index.
    ///
    /// Assumptions:
    ///
    /// Bounds checking has been completed prior and that the operation is valid in the higher
    /// dimensional space.
    fn apply_to_flat_index_unchecked(&self, i: usize, row_length: usize) -> usize {
        match *self {
            Self::Up => i - row_length,
            Self::Down => i + row_length,
            Self::Left => i - 1,
            Self::Right => i + 1,
        }
    }
}

/// A bitmask for the four possible directions a position can have.
#[derive(Debug, Clone, Copy, PartialEq)]
struct DirectionsMask(u8);

impl DirectionsMask {
    /// The single direction enums in order of the mask bit flags.
    const DIRECTIONS: [Direction; 4] = [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ];

    /// The up direction bit mask.
    const UP_MASK: u8 = 1;
    /// The down direction bit mask.
    const DOWN_MASK: u8 = 1 << 1;
    /// The left direction bit mask.
    const LEFT_MASK: u8 = 1 << 2;
    /// The right direction bit mask.
    const RIGHT_MASK: u8 = 1 << 3;

    /// The mask with no directions.
    const NONE: Self = Self::default();
    /// The mask with only the up direction.
    const UP: Self = Self::default().with_up();
    /// The mask with only the down direction.
    const DOWN: Self = Self::default().with_down();
    /// The mask with only the left direction.
    const LEFT: Self = Self::default().with_left();
    /// The mask with only the right direction.
    const RIGHT: Self = Self::default().with_right();
    /// The mask with all directions.
    const ALL: Self = Self::default()
        .with_up()
        .with_down()
        .with_left()
        .with_right();
    /// The mask with horizontal directions.
    const HORIZONTAL: Self = Self::default().with_left().with_right();
    /// The mask with vertical directions.
    const VERTICAL: Self = Self::default().with_up().with_down();
    /// The mask with up and left directions.
    const ABOVE_LEFT: Self = Self::default().with_up().with_left();
    /// The mask with up and right directions.
    const ABOVE_RIGHT: Self = Self::default().with_up().with_right();
    /// The mask with down and left directions.
    const BELOW_LEFT: Self = Self::default().with_down().with_left();
    /// The mask with down and right directions.
    const BELOW_RIGHT: Self = Self::default().with_down().with_right();

    /// Create the default empty mask.
    const fn default() -> Self {
        Self(0)
    }

    /// Add the up direction.
    const fn with_up(mut self) -> Self {
        self.0 |= Self::UP_MASK;
        self
    }

    /// Add the down direction.
    const fn with_down(mut self) -> Self {
        self.0 |= Self::DOWN_MASK;
        self
    }

    /// Add the left direction.
    const fn with_left(mut self) -> Self {
        self.0 |= Self::LEFT_MASK;
        self
    }

    /// Add the right direction.
    const fn with_right(mut self) -> Self {
        self.0 |= Self::RIGHT_MASK;
        self
    }

    /// Gets the number of directions set.
    const fn get_direction_count(&self) -> u32 {
        self.0.count_ones()
    }

    /// Gets the individual directions.
    fn get_directions(&self) -> impl Iterator<Item = Direction> {
        Self::DIRECTIONS
            .into_iter()
            .enumerate()
            .filter(|&(i, _)| self.0 & (1 << i) != 0)
            .map(|(_, direction)| direction)
    }

    /// Checks if a direction mask contains the given directions.
    fn contains(&self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    /// Removes directions from the mask. Returns true if at least one direction is removed.
    fn remove(&mut self, other: Self) -> bool {
        let result = self.0 & other.0 != 0;
        self.0 &= !other.0;
        result
    }

    /// Unions the direction mask.
    const fn union(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl BitOr for DirectionsMask {
    type Output = DirectionsMask;

    fn bitor(self, rhs: Self) -> Self::Output {
        self.union(rhs)
    }
}

impl From<Direction> for DirectionsMask {
    fn from(value: Direction) -> Self {
        match value {
            Direction::Up => DirectionsMask::UP,
            Direction::Down => DirectionsMask::DOWN,
            Direction::Left => DirectionsMask::LEFT,
            Direction::Right => DirectionsMask::RIGHT,
        }
    }
}

/// The possible tile types.
enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    BelowRight,
    BelowLeft,
    AboveRight,
    AboveLeft,
}

impl TryFrom<u8> for Tile {
    type Error = InputFileError;

    fn try_from(value: u8) -> InputFileResult<Self> {
        match value {
            b'#' => Ok(Self::Obstruction),
            b'.' => Ok(Self::Damaged),
            b'|' => Ok(Self::Vertical),
            b'-' => Ok(Self::Horizontal),
            b'F' => Ok(Self::BelowRight),
            b'7' => Ok(Self::BelowLeft),
            b'L' => Ok(Self::AboveRight),
            b'J' => Ok(Self::AboveLeft),
            _ => Err(InputFileError::InvalidInput("Invalid byte.".to_string())),
        }
    }
}

impl TryFrom<DirectionsMask> for Tile {
    type Error = InputFileError;

    fn try_from(value: DirectionsMask) -> InputFileResult<Self> {
        match value {
            DirectionsMask::ALL => Ok(Self::Damaged),
            DirectionsMask::VERTICAL => Ok(Self::Vertical),
            DirectionsMask::HORIZONTAL => Ok(Self::Horizontal),
            DirectionsMask::BELOW_RIGHT => Ok(Self::BelowRight),
            DirectionsMask::BELOW_LEFT => Ok(Self::BelowLeft),
            DirectionsMask::ABOVE_RIGHT => Ok(Self::AboveRight),
            DirectionsMask::ABOVE_LEFT => Ok(Self::AboveLeft),
            DirectionsMask::NONE => Ok(Self::Obstruction),
            _ => Err(InputFileError::InvalidInput(
                "Invalid direction mask.".to_string(),
            )),
        }
    }
}

impl Tile {
    /// Gets the base print cost for a tile.
    fn get_base_print_cost(&self) -> usize {
        match self {
            Self::Vertical => 2,
            Self::Horizontal => 3,
            Self::BelowRight => 5,
            Self::BelowLeft => 7,
            Self::AboveRight => 11,
            Self::AboveLeft => 13,
            _ => 0,
        }
    }

    /// Gets the possible directions.
    fn get_directions(&self) -> DirectionsMask {
        match self {
            Self::Damaged => DirectionsMask::ALL,
            Self::Vertical => DirectionsMask::VERTICAL,
            Self::Horizontal => DirectionsMask::HORIZONTAL,
            Self::BelowRight => DirectionsMask::BELOW_RIGHT,
            Self::BelowLeft => DirectionsMask::BELOW_LEFT,
            Self::AboveRight => DirectionsMask::ABOVE_RIGHT,
            Self::AboveLeft => DirectionsMask::ABOVE_LEFT,
            Self::Obstruction => DirectionsMask::NONE,
        }
    }
}

/// The union find data structure.
struct UnionFind {
    parents: Vec<usize>,
    sizes: Vec<usize>,
    n_components: usize,
}

impl UnionFind {
    /// Create a new union find data structure where all components are disconnected.
    fn new(n: usize) -> Self {
        Self {
            parents: (0..n).collect(),
            sizes: vec![1; n],
            n_components: n,
        }
    }

    /// Find the parent of the given index.
    ///
    /// Note:
    ///
    /// Path compression is performed during find.
    fn find(&mut self, mut x: usize) -> usize {
        while x != self.parents[x] {
            self.parents[x] = self.parents[self.parents[x]];
            x = self.parents[x];
        }

        x
    }

    /// Union the two indexes. Returns if two distinct components are merged.
    fn union(&mut self, x: usize, y: usize) -> bool {
        let mut x = self.find(x);
        let mut y = self.find(y);

        if x == y {
            return false;
        }

        if self.sizes[x] < self.sizes[y] {
            (x, y) = (y, x);
        }

        self.parents[y] = x;
        self.sizes[x] += self.sizes[y];
        self.n_components -= 1;

        true
    }
}

/// A queue that only enqueues if it is not currently in the queue.
struct UniqueQueue {
    data: VecDeque<usize>,
    in_queue: Vec<bool>,
}

impl UniqueQueue {
    /// Create a new unique queue with all indexes enqueued.
    fn new_full(n: usize) -> Self {
        Self {
            data: (0..n).collect(),
            in_queue: vec![true; n],
        }
    }

    /// Try pop an element from the front of the queue.
    fn pop_front(&mut self) -> Option<usize> {
        if let Some(x) = self.data.pop_front() {
            self.in_queue[x] = false;
            Some(x)
        } else {
            None
        }
    }

    /// Try push an element to the back of the queue. Returning if the element was successfully
    /// enqueued.
    fn push_back(&mut self, x: usize) -> bool {
        if self.in_queue[x] {
            return false;
        }

        self.in_queue[x] = true;
        self.data.push_back(x);

        true
    }
}

/// Converts a flattened index into its 2d coordinate.
fn flattened_index_to_coordinate(i: usize, row_length: usize) -> (isize, isize) {
    ((i / row_length) as isize, (i % row_length) as isize)
}

/// Try repair the graph using the positions in the queue.
///
/// A repair is possible if exactly two directions of a position is remaining.
fn try_repair(
    graph: &mut Vec<DirectionsMask>,
    n: usize,
    uf: &mut UnionFind,
    queue: &mut UniqueQueue,
    known: &mut Vec<Direction>,
    undecided: &mut Vec<Direction>,
) {
    while let Some(i) = queue.pop_front() {
        known.clear();
        undecided.clear();

        for direction in graph[i].clone().get_directions() {
            let j = direction.apply_to_flat_index_unchecked(i, n);

            if !graph[j].contains(direction.get_opposite_direction().into()) {
                graph[i].remove(direction.into());
                continue;
            }

            if graph[j].get_direction_count() == 2 {
                known.push(direction);
            } else {
                undecided.push(direction);
            }
        }

        if known.len() + undecided.len() == 2 {
            known.extend_from_slice(&undecided);
            undecided.clear();
        }

        if known.len() == 2 {
            for direction in known.iter() {
                let j = direction.apply_to_flat_index_unchecked(i, n);

                if !uf.union(i, j) {
                    continue;
                }

                queue.push_back(j);
            }

            for direction in undecided.iter() {
                let j = direction.apply_to_flat_index_unchecked(i, n);

                graph[i].remove((*direction).into());
                queue.push_back(j);
            }
        }
    }
}

/// Day 9 solver.
pub struct Solver<R> {
    reader: R,
    n: usize,
    graph: Vec<DirectionsMask>,
}

impl<R> Solver<R>
where
    R: BufRead,
{
    /// Parse the graph from the input and store the results directly in the solver struct.
    ///
    /// As part of this parsing, directions that will lead out of bounds are pruned, allowing
    /// bound checking to be skipped in the future.
    ///
    /// Errors:
    ///
    /// Returns `Err` if:
    /// - The file does not exist or could not be read.
    /// - The tile value is not valid.
    fn parse_graph(&mut self) -> InputFileResult<()> {
        for line in self.reader.by_ref().lines() {
            let line = line?;
            if line.is_empty() {
                continue;
            }

            self.n = line.len();
            self.graph.extend(
                line.bytes()
                    .map(|c| Tile::try_from(c))
                    .collect::<InputFileResult<Vec<Tile>>>()?
                    .into_iter()
                    .map(|tile| tile.get_directions()),
            )
        }

        let m = self.graph.len() / self.n;

        // Prune out of bounds directions.
        for (i, directions) in self.graph.iter_mut().enumerate() {
            for direction in directions.clone().get_directions() {
                let (row, col) =
                    direction.apply_to_coordinate(flattened_index_to_coordinate(i, self.n));

                if 0 <= row && row < m as isize && 0 <= col && col < self.n as isize {
                    continue;
                }

                directions.remove(direction.into());
            }
        }

        Ok(())
    }

    /// Get the cached graph.
    ///
    /// If it has not been cached, parse and store the graph using [`parse_graph`].
    ///
    /// Errors:
    ///
    /// See [`parse_graph`].
    fn get_or_parse_graph(&mut self) -> InputFileResult<(Vec<DirectionsMask>, usize)> {
        if self.n == 0 {
            self.parse_graph()?;
        }

        Ok((
            // Graph must be cloned as each part mutates the graph.
            self.graph.clone(),
            self.n,
        ))
    }
}

impl<R> super::Solver<R> for Solver<R>
where
    R: BufRead + Seek,
{
    fn new(reader: R) -> Self {
        Self {
            reader,
            n: 0,
            graph: Vec::new(),
        }
    }

    fn reset_reader(&mut self) -> InputFileResult<()> {
        self.reader.seek(SeekFrom::Start(0))?;

        Ok(())
    }

    fn day() -> u8 {
        9
    }

    fn part_1(&mut self) -> Result<String> {
        let (mut graph, n) = self.get_or_parse_graph()?;

        let mut uf = UnionFind::new(graph.len());
        let mut queue = UniqueQueue::new_full(graph.len());
        let mut known = Vec::with_capacity(4);
        let mut undecided = Vec::with_capacity(4);

        try_repair(
            &mut graph,
            n,
            &mut uf,
            &mut queue,
            &mut known,
            &mut undecided,
        );

        let mut result = 0;
        for (k, adjacent) in graph.into_iter().enumerate() {
            let (i, j) = flattened_index_to_coordinate(k, n);
            let position_factor = 1 + i + j * 1000;
            if let Ok(tile) = Tile::try_from(adjacent) {
                result += position_factor as usize * tile.get_base_print_cost();
            }
        }

        Ok(result.to_string())
    }

    fn part_2(&mut self) -> Result<String> {
        let (mut graph, n) = self.get_or_parse_graph()?;

        let obstacle_count = graph
            .iter()
            .filter(|direction| direction.get_direction_count() == 0)
            .count();

        let mut uf = UnionFind::new(graph.len());
        let mut queue = UniqueQueue::new_full(graph.len());
        let mut unconfirmed = (0..graph.len()).collect::<Vec<_>>();
        let mut known = Vec::with_capacity(4);
        let mut undecided = Vec::with_capacity(4);

        while uf.n_components != obstacle_count + 1 {
            try_repair(
                &mut graph,
                n,
                &mut uf,
                &mut queue,
                &mut known,
                &mut undecided,
            );

            unconfirmed.retain(|&i| graph[i].get_direction_count() > 2);
            // Prune any directions from unconfirmed positions, where it will connect to another
            // unconfirmed position within the same component.
            for &i in &unconfirmed {
                let component = uf.find(i);

                for direction in graph[i].clone().get_directions() {
                    let j = direction.apply_to_flat_index_unchecked(i, n);

                    if graph[j].get_direction_count() == 2 || component != uf.find(j) {
                        continue;
                    }

                    graph[i].remove(direction.into());
                    graph[j].remove(direction.get_opposite_direction().into());

                    queue.push_back(i);
                    queue.push_back(j);
                }
            }
        }

        let mut result = 0;
        for (k, adjacent) in graph.into_iter().enumerate() {
            let (i, j) = flattened_index_to_coordinate(k, n);
            let position_factor = 1 + i + j * 1000;
            let tile = Tile::try_from(adjacent)?;

            result += position_factor as usize * tile.get_base_print_cost();
        }

        Ok(result.to_string())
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
            ...#..
            ......
            F...F.
            L..7..
            ......
            ...#..
        "),
        "290521"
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
            ...#..
            ......
            F...F.
            L..7..
            ......
            ...#..
        "),
        "662985",
    )]
    fn test_part_2(#[case] input: &str, #[case] expected: &str) {
        let reader = io::Cursor::new(input);
        let mut solver = Solver::new(reader);

        let result = solver.part_2().expect("Solver should not fail.");

        assert_eq!(expected, result);
    }
}
