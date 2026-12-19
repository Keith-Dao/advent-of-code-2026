//! The day 9 solver.

use super::{InputFileError, InputFileResult, Result};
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
    fn get_directions(&self) -> Vec<Self> {
        [Self::UP, Self::DOWN, Self::LEFT, Self::RIGHT]
            .into_iter()
            .filter(|mask| self.contains(*mask))
            .collect()
    }

    /// Creates a direction mask from coordinate changes.
    fn from_coordinate_change(coordinate_change: (isize, isize)) -> InputFileResult<Self> {
        match coordinate_change {
            (-1, 0) => Ok(Self::UP),
            (1, 0) => Ok(Self::DOWN),
            (0, -1) => Ok(Self::LEFT),
            (0, 1) => Ok(Self::RIGHT),
            _ => Err(InputFileError::InvalidInput(format!(
                "Invalid coordinate change: {:?}",
                coordinate_change
            ))),
        }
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

    /// Removes directions from the mask.
    fn remove(&self, other: Self) -> Self {
        Self {
            up: self.up ^ (self.up & other.up),
            down: self.down ^ (self.down & other.down),
            left: self.left ^ (self.left & other.left),
            right: self.right ^ (self.right & other.right),
        }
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

fn is_blocked_above(c: u8) -> bool {
    match c {
        b'|' | b'F' | b'7' | b'.' => false,
        _ => true,
    }
}

fn is_blocked_below(c: u8) -> bool {
    match c {
        b'|' | b'L' | b'J' | b'.' => false,
        _ => true,
    }
}

fn is_blocked_left(c: u8) -> bool {
    match c {
        b'-' | b'F' | b'L' | b'.' => false,
        _ => true,
    }
}

fn is_blocked_right(c: u8) -> bool {
    match c {
        b'-' | b'7' | b'J' | b'.' => false,
        _ => true,
    }
}

fn get_base_print(c: u8) -> usize {
    match c {
        b'|' => 2,
        b'-' => 3,
        b'F' => 5,
        b'7' => 7,
        b'L' => 11,
        b'J' => 13,
        _ => panic!("Invalid c"),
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
        let mut lines = Vec::with_capacity(200);
        for line in self.reader.by_ref().lines() {
            let line = line.map_err(InputFileError::from)?;
            if line.is_empty() {
                continue;
            }
            if lines.is_empty() {
                lines.push(vec![b'#'; line.len() + 2]);
            }

            let mut line = line.bytes().collect::<Vec<_>>();
            line.insert(0, b'#');
            line.push(b'#');
            lines.push(line);
        }
        lines.push(lines[0].clone());

        let mut has_changes = true;
        while has_changes {
            has_changes = false;

            for i in 1..lines.len() - 1 {
                for j in 1..lines[i].len() - 1 {
                    if lines[i][j] != b'.' {
                        continue;
                    }

                    let above_blocked = is_blocked_above(lines[i - 1][j]);
                    let below_blocked = is_blocked_below(lines[i + 1][j]);
                    let left_blocked = is_blocked_left(lines[i][j - 1]);
                    let right_blocked = is_blocked_right(lines[i][j + 1]);

                    let trace_above = !above_blocked && lines[i - 1][j] != b'.';
                    let trace_below = !below_blocked && lines[i + 1][j] != b'.';
                    let trace_left = !left_blocked && lines[i][j - 1] != b'.';
                    let trace_right = !right_blocked && lines[i][j + 1] != b'.';

                    let new_c = match (trace_above, trace_below, trace_left, trace_right) {
                        (true, true, false, false) => b'|',
                        (true, false, true, false) => b'J',
                        (true, false, false, true) => b'L',
                        (false, true, true, false) => b'7',
                        (false, true, false, true) => b'F',
                        (false, false, true, true) => b'-',
                        _ => b'.',
                    };
                    if new_c != b'.' {
                        lines[i][j] = new_c;
                        has_changes = true;
                        continue;
                    }

                    let new_c = match (above_blocked, below_blocked, left_blocked, right_blocked) {
                        (true, true, false, false) => b'-',
                        (true, false, true, false) => b'F',
                        (true, false, false, true) => b'7',
                        (false, true, true, false) => b'L',
                        (false, true, false, true) => b'J',
                        (false, false, true, true) => b'|',
                        _ => continue,
                    };

                    lines[i][j] = new_c;
                    has_changes = true;
                }
            }
        }

        let mut result = 0;
        for (i, row) in lines.into_iter().enumerate() {
            for (j, c) in row.into_iter().enumerate() {
                if c == b'#' || c == b'.' {
                    continue;
                }

                let position_factor = i + (j - 1) * 1000;
                result += position_factor * get_base_print(c);
            }
        }

        Ok(result.to_string())
    }

    fn part_2(&mut self) -> Result<String> {
        let mut graph = Vec::new();

        for line in self.reader.by_ref().lines() {
            let line = line.map_err(InputFileError::from)?;
            if line.is_empty() {
                continue;
            }

            graph.push(
                line.bytes()
                    .map(|c| Tile::try_from(c))
                    .collect::<InputFileResult<Vec<Tile>>>()?
                    .into_iter()
                    .map(|tile| tile.get_directions())
                    .collect::<Vec<_>>(),
            )
        }

        let m = graph.len();
        let n = graph[0].len();

        let mut changed = true;
        while changed {
            changed = false;

            for i in 0..m {
                for j in 0..n {
                    if graph[i][j].get_direction_count() == 2
                        || graph[i][j].get_direction_count() == 0
                    {
                        continue;
                    }

                    graph[i][j] = graph[i][j]
                        .get_directions()
                        .into_iter()
                        .filter(|direction| {
                            let (n_i, n_j) = direction
                                .apply_to_coordinate((i as isize, j as isize))
                                .expect("get_directions results are all single directions.");

                            0 <= n_i
                                && n_i < m as isize
                                && 0 <= n_j
                                && n_j < n as isize
                                && graph[n_i as usize][n_j as usize].contains(
                                    direction
                                        .get_opposite_direction()
                                        .expect("get_direction results are all single directions."),
                                )
                        })
                        .fold(DirectionsMask::NONE, |result, direction| result | direction);

                    let done_adjacent = graph[i][j]
                        .get_directions()
                        .into_iter()
                        .filter(|direction| {
                            let (n_i, n_j) = direction
                                .apply_to_coordinate((i as isize, j as isize))
                                .expect("get_directions results are all single directions.");
                            graph[n_i as usize][n_j as usize].get_direction_count() == 2
                        })
                        .fold(DirectionsMask::NONE, |result, direction| result | direction);

                    if done_adjacent.get_direction_count() == 2 {
                        graph[i][j] = done_adjacent;
                    } else if done_adjacent.get_direction_count() == 1 {
                        let mut node_1 = (i as isize, j as isize);
                        let mut node_2 = done_adjacent.apply_to_coordinate(node_1)?;
                        while graph[node_2.0 as usize][node_2.1 as usize].get_direction_count() == 2
                        {
                            (node_1, node_2) = (
                                node_2,
                                graph[node_2.0 as usize][node_2.1 as usize]
                                    .get_directions()
                                    .into_iter()
                                    .map(|direction| {
                                        direction.apply_to_coordinate(node_2).expect(
                                            "get_directions results are all single directions.",
                                        )
                                    })
                                    .find(|&position| position != node_1)
                                    .unwrap(),
                            );
                        }

                        let coordinate_change = (node_2.0 - i as isize, node_2.1 - j as isize);
                        if let Ok(direction_mask) =
                            DirectionsMask::from_coordinate_change(coordinate_change)
                        {
                            graph[i][j] = graph[i][j].remove(direction_mask);
                            graph[node_2.0 as usize][node_2.1 as usize] = graph[node_2.0 as usize]
                                [node_2.1 as usize]
                                .remove(direction_mask.get_opposite_direction()?);
                        }

                        changed = true;
                    }
                }
            }
        }

        let mut result = 0;
        for (i, row) in graph.into_iter().enumerate() {
            for (j, adjacent) in row.into_iter().enumerate() {
                let position_factor = 1 + i + j * 1000;
                let tile = Tile::try_from(adjacent)?;

                result += position_factor as usize * tile.get_base_print_cost();
            }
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
