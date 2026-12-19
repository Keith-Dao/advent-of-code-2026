//! The day 9 solver.

use super::{InputFileError, InputFileResult, Result};
use std::collections::VecDeque;
use std::io::{BufRead, Seek, SeekFrom};
use std::ops::BitOr;

#[derive(Debug, Clone, Copy, PartialEq)]
struct DirectionsMask {
    up: bool,
    down: bool,
    left: bool,
    right: bool,
}

impl DirectionsMask {
    const NONE: Self = Self::default();
    const UP: Self = Self::default().with_up();
    const DOWN: Self = Self::default().with_down();
    const LEFT: Self = Self::default().with_left();
    const RIGHT: Self = Self::default().with_right();
    const ALL: Self = Self::default()
        .with_up()
        .with_down()
        .with_left()
        .with_right();
    const HORIZONTAL: Self = Self::default().with_left().with_right();
    const VERTICAL: Self = Self::default().with_up().with_down();
    const ABOVE_LEFT: Self = Self::default().with_up().with_left();
    const ABOVE_RIGHT: Self = Self::default().with_up().with_right();
    const BELOW_LEFT: Self = Self::default().with_down().with_left();
    const BELOW_RIGHT: Self = Self::default().with_down().with_right();

    /// Create the default empty mask.
    const fn default() -> Self {
        Self {
            up: false,
            down: false,
            left: false,
            right: false,
        }
    }

    /// Add the up direction.
    const fn with_up(mut self) -> Self {
        self.up = true;
        self
    }

    /// Add the down direction.
    const fn with_down(mut self) -> Self {
        self.down = true;
        self
    }

    /// Add the left direction.
    const fn with_left(mut self) -> Self {
        self.left = true;
        self
    }

    /// Add the right direction.
    const fn with_right(mut self) -> Self {
        self.right = true;
        self
    }

    /// Gets the number of directions set.
    const fn get_direction_count(&self) -> u32 {
        self.up as u32 + self.down as u32 + self.left as u32 + self.right as u32
    }

    /// Gets the individual directions.
    fn get_directions(&self) -> impl Iterator<Item = Self> {
        [Self::UP, Self::DOWN, Self::LEFT, Self::RIGHT]
            .into_iter()
            .filter(|mask| self.contains(*mask))
    }

    /// Get the coordinate change for a mask with one direction.
    ///
    /// Errors:
    ///
    /// A [`InputFileError::InvalidInput`] is returned if this function is called on a direction
    /// mask that does not have exactly one direction.
    fn get_coordinate_change(&self) -> InputFileResult<(isize, isize)> {
        match *self {
            Self::UP => Ok((-1, 0)),
            Self::DOWN => Ok((1, 0)),
            Self::LEFT => Ok((0, -1)),
            Self::RIGHT => Ok((0, 1)),
            _ => Err(InputFileError::InvalidInput(format!(
                "get_coordinate_change can only be used for a single direction. Use get_coordinate_changes instead."
            ))),
        }
    }

    /// Gets the opposite direction of a single direction.
    fn get_opposite_direction(&self) -> InputFileResult<Self> {
        match *self {
            Self::UP => Ok(Self::DOWN),
            Self::DOWN => Ok(Self::UP),
            Self::LEFT => Ok(Self::RIGHT),
            Self::RIGHT => Ok(Self::LEFT),
            _ => Err(InputFileError::InvalidInput(format!(
                "get_opposite_direction can only be used for a single direction."
            ))),
        }
    }

    /// Checks if a direction mask contains the given directions.
    fn contains(&self, other: Self) -> bool {
        self.up & other.up == other.up
            && self.down & other.down == other.down
            && self.left & other.left == other.left
            && self.right & other.right == other.right
    }

    /// Removes directions from the mask. Returns true if at least one direction is removed.
    fn remove(&mut self, other: Self) -> bool {
        let mut result = false;
        if self.up & other.up {
            self.up = false;
            result = true;
        }

        if self.down & other.down {
            self.down = false;
            result = true;
        }

        if self.left & other.left {
            self.left = false;
            result = true;
        }

        if self.right & other.right {
            self.right = false;
            result = true;
        }

        result
    }

    /// Applies a single direction to a coordinate to get the new coordinate.
    fn apply_to_coordinate(&self, coordinate: (isize, isize)) -> InputFileResult<(isize, isize)> {
        let coordinate_change = self.get_coordinate_change()?;
        Ok((
            coordinate.0 + coordinate_change.0,
            coordinate.1 + coordinate_change.1,
        ))
    }

    /// Unions the direction mask.
    const fn union(self, rhs: Self) -> Self {
        Self {
            up: self.up | rhs.up,
            down: self.down | rhs.down,
            left: self.left | rhs.left,
            right: self.right | rhs.right,
        }
    }
}

impl BitOr for DirectionsMask {
    type Output = DirectionsMask;

    fn bitor(self, rhs: Self) -> Self::Output {
        self.union(rhs)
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
            _ => Err(InputFileError::InvalidInput(format!(
                "Invalid byte: {}",
                value
            ))),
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
            _ => Err(InputFileError::InvalidInput(format!(
                "Invalid direction mask: {:?}",
                value,
            ))),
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

struct UnionFind {
    parents: Vec<usize>,
    sizes: Vec<usize>,
    n_components: usize,
}

impl UnionFind {
    fn new(n: usize) -> Self {
        Self {
            parents: (0..n).collect(),
            sizes: vec![1; n],
            n_components: n,
        }
    }

    fn find(&mut self, mut x: usize) -> usize {
        while x != self.parents[x] {
            self.parents[x] = self.parents[self.parents[x]];
            x = self.parents[x];
        }

        x
    }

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

fn flat_to_2d(i: usize, row_length: usize) -> (isize, isize) {
    ((i / row_length) as isize, (i % row_length) as isize)
}

fn to_flat((i, j): (isize, isize), row_length: usize) -> usize {
    i as usize * row_length + j as usize
}

struct UniqueQueue {
    data: VecDeque<usize>,
    in_queue: Vec<bool>,
}

impl UniqueQueue {
    fn new(n: usize) -> Self {
        Self {
            data: (0..n).collect(),
            in_queue: vec![true; n],
        }
    }

    fn pop_front(&mut self) -> Option<usize> {
        if let Some(x) = self.data.pop_front() {
            self.in_queue[x] = false;
            Some(x)
        } else {
            None
        }
    }

    fn push_back(&mut self, x: usize) -> bool {
        if self.in_queue[x] {
            return false;
        }

        self.in_queue[x] = true;
        self.data.push_back(x);

        true
    }
}

fn prune_out_of_bounds(graph: &mut Vec<DirectionsMask>, n: usize) {
    let m = graph.len() / n;
    for (i, directions) in graph.iter_mut().enumerate() {
        for direction in directions.clone().get_directions() {
            let (n_i, n_j) = direction
                .apply_to_coordinate(flat_to_2d(i, n))
                .expect("get_directions only returns single directions.");

            if 0 <= n_i && n_i < m as isize && 0 <= n_j && n_j < n as isize {
                continue;
            }

            directions.remove(direction);
        }
    }
}

fn apply_known(
    graph: &mut Vec<DirectionsMask>,
    n: usize,
    uf: &mut UnionFind,
    queue: &mut UniqueQueue,
    known: &mut Vec<DirectionsMask>,
    undecided: &mut Vec<DirectionsMask>,
    i: usize,
) {
    known.clear();
    undecided.clear();

    for direction in graph[i].clone().get_directions() {
        let j = to_flat(
            direction
                .apply_to_coordinate(flat_to_2d(i, n))
                .expect("get_directions only returns single directions."),
            n,
        );

        if !graph[j].contains(
            direction
                .get_opposite_direction()
                .expect("get_directions only returns single directions."),
        ) {
            graph[i].remove(direction);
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
        for direction in known {
            let j = to_flat(
                direction
                    .apply_to_coordinate(flat_to_2d(i, n))
                    .expect("get_directions only returns single directions."),
                n,
            );

            if !uf.union(i, j) {
                continue;
            }

            queue.push_back(j);
        }

        for direction in undecided {
            let j = to_flat(
                direction
                    .apply_to_coordinate(flat_to_2d(i, n))
                    .expect("get_directions only returns single directions."),
                n,
            );

            graph[i].remove(*direction);
            queue.push_back(j);
        }
    }
}

/// Day 9 solver.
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
        9
    }

    fn part_1(&mut self) -> Result<String> {
        let mut graph = Vec::new();
        let mut n = 0;

        for line in self.reader.by_ref().lines() {
            let line = line.map_err(InputFileError::from)?;
            if line.is_empty() {
                continue;
            }

            n = line.len();
            graph.extend(
                line.bytes()
                    .map(|c| Tile::try_from(c))
                    .collect::<InputFileResult<Vec<Tile>>>()?
                    .into_iter()
                    .map(|tile| tile.get_directions()),
            )
        }

        let n = n;

        let mut uf = UnionFind::new(graph.len());
        let mut queue = UniqueQueue::new(graph.len());
        let mut known = Vec::with_capacity(2);
        let mut undecided = Vec::with_capacity(4);

        prune_out_of_bounds(&mut graph, n);
        while let Some(i) = queue.pop_front() {
            apply_known(
                &mut graph,
                n,
                &mut uf,
                &mut queue,
                &mut known,
                &mut undecided,
                i,
            );
        }

        let mut result = 0;
        for (k, adjacent) in graph.into_iter().enumerate() {
            let (i, j) = flat_to_2d(k, n);
            let position_factor = 1 + i + j * 1000;
            if let Ok(tile) = Tile::try_from(adjacent) {
                result += position_factor as usize * tile.get_base_print_cost();
            }
        }

        Ok(result.to_string())
    }

    fn part_2(&mut self) -> Result<String> {
        let mut graph = Vec::new();
        let mut n = 0;

        for line in self.reader.by_ref().lines() {
            let line = line.map_err(InputFileError::from)?;
            if line.is_empty() {
                continue;
            }

            n = line.len();
            graph.extend(
                line.bytes()
                    .map(|c| Tile::try_from(c))
                    .collect::<InputFileResult<Vec<Tile>>>()?
                    .into_iter()
                    .map(|tile| tile.get_directions()),
            )
        }

        let n = n;
        let target_components = graph
            .iter()
            .filter(|direction| direction.get_direction_count() == 0)
            .count();

        let mut uf = UnionFind::new(graph.len());
        let mut queue = UniqueQueue::new(graph.len());
        let mut known = Vec::with_capacity(2);
        let mut undecided = Vec::with_capacity(4);

        prune_out_of_bounds(&mut graph, n);
        while uf.n_components != target_components + 1 {
            while let Some(i) = queue.pop_front() {
                apply_known(
                    &mut graph,
                    n,
                    &mut uf,
                    &mut queue,
                    &mut known,
                    &mut undecided,
                    i,
                );
            }

            for i in 0..graph.len() {
                if graph[i].get_direction_count() == 0 || graph[i].get_direction_count() == 2 {
                    continue;
                }

                let parent = uf.find(i);

                for direction in graph[i].clone().get_directions() {
                    let j = to_flat(
                        direction
                            .apply_to_coordinate(flat_to_2d(i, n))
                            .expect("get_directions only returns single directions."),
                        n,
                    );

                    if graph[j].get_direction_count() == 2 || parent != uf.find(j) {
                        continue;
                    }

                    graph[i].remove(direction);
                    graph[j].remove(direction.get_opposite_direction()?);

                    queue.push_back(i);
                    queue.push_back(j);
                }
            }
        }

        let mut result = 0;
        for (k, adjacent) in graph.into_iter().enumerate() {
            let (i, j) = flat_to_2d(k, n);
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
