//! The day 9 solver.

use super::{InputFileError, InputFileResult, Result};
use std::collections::{HashMap, HashSet};
use std::io::{BufRead, Seek, SeekFrom};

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

fn get_dir(c: u8) -> Vec<(isize, isize)> {
    match c {
        b'.' => vec![(0, 1), (0, -1), (1, 0), (-1, 0)],
        b'|' => vec![(1, 0), (-1, 0)],
        b'-' => vec![(0, 1), (0, -1)],
        b'F' => vec![(1, 0), (0, 1)],
        b'7' => vec![(1, 0), (0, -1)],
        b'L' => vec![(-1, 0), (0, 1)],
        b'J' => vec![(-1, 0), (0, -1)],
        _ => vec![],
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
        let mut graph = HashMap::new();

        for (i, line) in self.reader.by_ref().lines().enumerate() {
            let line = line.map_err(InputFileError::from)?;
            if line.is_empty() {
                continue;
            }

            for (j, c) in line.bytes().enumerate() {
                if c == b'#' {
                    continue;
                }

                graph.insert(
                    (i as isize, j as isize),
                    get_dir(c)
                        .into_iter()
                        .map(|(d_i, d_j)| (i as isize + d_i, j as isize + d_j))
                        .collect::<HashSet<_>>(),
                );
            }
        }

        let mut has_change = true;
        while has_change {
            has_change = false;

            let keys = graph.keys().copied().collect::<Vec<_>>();

            for current in keys {
                if graph[&current].len() == 2 {
                    continue;
                }

                *graph.get_mut(&current).unwrap() = graph[&current]
                    .iter()
                    .filter(|position| {
                        graph.contains_key(position) && graph[position].contains(&current)
                    })
                    .copied()
                    .collect();

                let done_adjacent = graph[&current]
                    .iter()
                    .filter(|position| graph[*position].len() == 2)
                    .copied()
                    .collect::<HashSet<_>>();

                if done_adjacent.len() == 2 {
                    *graph.get_mut(&current).unwrap() = done_adjacent;
                } else if done_adjacent.len() == 1 {
                    let mut node_1 = current;
                    let mut node_2 = done_adjacent.into_iter().next().unwrap();
                    while graph[&node_2].len() == 2 {
                        (node_1, node_2) = (
                            node_2,
                            graph[&node_2]
                                .iter()
                                .filter(|position| **position != node_1)
                                .next()
                                .copied()
                                .unwrap(),
                        )
                    }

                    graph.get_mut(&current).unwrap().remove(&node_2);
                }

                has_change = true;
            }
        }

        let mut result = 0;
        for ((i, j), adjacent) in graph {
            let position_factor = 1 + i + j * 1000;
            let mut direction = [false; 4];
            let left = 0;
            let right = 1;
            let up = 2;
            let down = 3;

            for (o_i, o_j) in adjacent {
                direction[if o_i == i {
                    if o_j < j { left } else { right }
                } else {
                    if o_i < i { up } else { down }
                }] = true;
            }

            let c = match direction {
                [true, true, false, false] => b'-',
                [true, false, true, false] => b'J',
                [true, false, false, true] => b'7',
                [false, true, true, false] => b'L',
                [false, true, false, true] => b'F',
                [false, false, true, true] => b'|',
                _ => panic!("Invalid state {} {} {:?}", i, j, direction),
            };

            result += position_factor as usize * get_base_print(c);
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
