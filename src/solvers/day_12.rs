//! The day 12 solver.

use super::{Error, InputFileError, InputFileResult, Result};
use hash::UsizeHashMap;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::io::{BufRead, Seek, SeekFrom};

/// Module for the custom hash.
mod hash {
    use std::collections::HashMap;
    use std::hash::{BuildHasher, Hasher};

    /// A simple hash for usize.
    pub(super) struct UsizeHasher {
        state: u64,
    }

    impl Hasher for UsizeHasher {
        fn write(&mut self, _bytes: &[u8]) {
            panic!("Invalid usage. Please use write_usize.")
        }

        fn write_usize(&mut self, i: usize) {
            let i = i as u64;
            let mut result = self.state ^ i;
            result = result.wrapping_mul(0x9E37_79B9_7F4A_7C15);
            result ^= result >> 32;
            self.state = result
        }

        fn finish(&self) -> u64 {
            self.state
        }
    }

    /// The builder for the simple usize hasher.
    #[derive(Default)]
    pub(super) struct BuildUsizeHasher;

    impl BuildHasher for BuildUsizeHasher {
        type Hasher = UsizeHasher;

        fn build_hasher(&self) -> Self::Hasher {
            UsizeHasher { state: 0 }
        }
    }

    /// The type alias for a hashmap using the simple usize hasher.
    pub(super) type UsizeHashMap<V> = HashMap<usize, V, BuildUsizeHasher>;
}

#[derive(Debug, PartialEq, Hash, Eq, Clone, Copy, PartialOrd, Ord)]
enum Door {
    Top = 0,
    Right = 1,
    Bottom = 2,
    Left = 3,
}

fn to_coord(door: Door, n: usize) -> usize {
    match door {
        Door::Top => n / 2,
        Door::Right => n / 2 * n + n - 1,
        Door::Bottom => (n - 1) * n + n / 2,
        Door::Left => n / 2 * n,
    }
}

const DOORS: [Door; 4] = [Door::Top, Door::Right, Door::Bottom, Door::Left];

struct Room {
    name: u8,
    width: usize,
    recursive_graph: String,
    mundane_graph: String,
}

fn parse_one_room<R: BufRead>(
    reader: &mut R,
    buffer: &mut String,
) -> InputFileResult<Option<Room>> {
    buffer.clear();
    if reader.read_line(buffer)? == 0 {
        return Ok(None);
    }

    let room = buffer.as_bytes()[6];

    // Blank line
    let _ = reader.read_line(buffer)?;

    buffer.clear();
    let mut room_width = 0;
    let mut last_length = 0;
    while reader.read_line(buffer)? > 1 {
        buffer.truncate(buffer.trim_end().len());
        if buffer.len() == last_length {
            break;
        }

        if room_width == 0 {
            room_width = buffer.len();
        }
        last_length = buffer.len();
    }
    let recursive_graph = buffer.clone();

    buffer.clear();
    let mut last_length = 0;
    while reader.read_line(buffer)? > 0 {
        buffer.truncate(buffer.trim_end().len());
        if buffer.len() == last_length {
            break;
        }

        last_length = buffer.len();
    }
    let mundane_graph = buffer.clone();

    // Blank line
    let _ = reader.read_line(buffer)?;

    Ok(Some(Room {
        name: room,
        width: room_width,
        recursive_graph,
        mundane_graph,
    }))
}

/// Day 12 solver.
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
        12
    }

    fn part_1(&mut self) -> Result<String> {
        let mut buffer = String::new();
        let mut recursive_graph = HashMap::new();
        let mut mundane_graph = HashMap::new();
        let mut n = 0;

        while let Some(room) = parse_one_room(&mut self.reader, &mut buffer)? {
            recursive_graph.insert(room.name, room.recursive_graph);
            mundane_graph.insert(room.name, room.mundane_graph);
            n = room.width;
        }

        let mut node_steps = HashMap::new();
        let mut seen = vec![false; n * n];
        let mut target_doors = vec![DOORS[0]; n * n];
        for door in DOORS {
            target_doors[to_coord(door, n)] = door;
        }

        for (room_id, graph) in mundane_graph {
            let mut room_steps = HashMap::new();
            for start_door in DOORS {
                let start_coord = to_coord(start_door, n);

                let mut queue = VecDeque::from([start_coord]);
                seen.fill(false);
                seen[start_coord] = true;
                let mut steps = 0;
                let mut count = target_doors.len();

                while count > 0 && !queue.is_empty() {
                    steps += 1;
                    for _ in 0..queue.len() {
                        let flat_i = queue.pop_front().unwrap();
                        let i = flat_i / n;
                        let j = flat_i % n;

                        for [d_i, d_j] in [0, 1, 0, -1, 0].array_windows() {
                            let n_i = i as isize + d_i;
                            let n_j = j as isize + d_j;

                            if 0 > n_i || 0 > n_j {
                                continue;
                            }

                            let n_i = n_i as usize;
                            let n_j = n_j as usize;
                            let next = n_i * n + n_j;
                            if n_i >= n || n_j >= n || seen[next] || graph.as_bytes()[next] == b'#'
                            {
                                continue;
                            }

                            seen[next] = true;
                            if start_door < target_doors[next] {
                                count -= 1;

                                room_steps
                                    .entry(start_door)
                                    .or_insert(Vec::new())
                                    .push((target_doors[next], steps));
                                room_steps
                                    .entry(target_doors[next])
                                    .or_insert(Vec::new())
                                    .push((start_door, steps));

                                // All mundane rooms only have one opening in the middle of each
                                // side. Thus, there is never a case where there is a shortest path
                                // that crosses an exit door that is not the target door.
                                continue;
                            }

                            queue.push_back(next);
                        }
                    }
                }
            }

            node_steps.insert(room_id, room_steps);
        }

        let mut heap = BinaryHeap::new();
        let mut new_node_steps = HashMap::default();
        let mut seen = UsizeHashMap::default();
        for _ in 0..8 {
            new_node_steps.clear();

            for (&primary_room_id, graph) in &recursive_graph {
                let mut room_steps = HashMap::new();
                for start_door in DOORS {
                    let start_coord = to_coord(start_door, n);
                    let target_doors = DOORS
                        .into_iter()
                        .filter(|&door| start_door < door)
                        .map(|door| to_coord(door, n) * 4 + door as usize)
                        .collect::<HashSet<_>>();

                    heap.clear();
                    heap.push(Reverse((0i64, start_coord, start_door)));
                    seen.clear();
                    seen.insert(start_coord * 4 + start_door as usize, 0i64);

                    while let Some(Reverse((curr_cost, flat_i, door))) = heap.pop() {
                        if let Some(&prev_cost) = seen.get(&(flat_i * 4 + door as usize))
                            && prev_cost < curr_cost
                        {
                            continue;
                        }

                        if target_doors.contains(&(flat_i * 4 + door as usize)) {
                            room_steps
                                .entry(start_door)
                                .or_insert(Vec::new())
                                .push((door, curr_cost));
                            room_steps
                                .entry(door)
                                .or_insert(Vec::new())
                                .push((start_door, curr_cost));

                            // Similar to the mundane graph, there wont be a shortest path that
                            // passes through an exit door that is not the target.
                            continue;
                        }

                        let subgraph = &node_steps[&graph.as_bytes()[flat_i]];
                        let i = flat_i / n;
                        let j = flat_i % n;

                        let graph = if let Some(graph) = subgraph.get(&door) {
                            graph
                        } else {
                            continue;
                        };

                        for &(next_door, cost) in graph {
                            let next_cost = curr_cost + cost;

                            if target_doors.contains(&(flat_i * 4 + next_door as usize)) {
                                let next = flat_i;
                                if let Some(&prev_cost) = seen.get(&(next * 4 + next_door as usize))
                                    && prev_cost <= next_cost
                                {
                                    continue;
                                }

                                seen.insert(next * 4 + next_door as usize, next_cost);
                                heap.push(Reverse((next_cost, next, next_door)));
                                continue;
                            }

                            let next_cost = next_cost + 1;

                            let (d_i, d_j) = match next_door {
                                Door::Bottom => (1, 0),
                                Door::Top => (-1, 0),
                                Door::Left => (0, -1),
                                Door::Right => (0, 1),
                            };

                            let n_i = i as isize + d_i;
                            let n_j = j as isize + d_j;
                            if n_i < 0 || n_j < 0 {
                                continue;
                            }

                            let n_i = n_i as usize;
                            let n_j = n_j as usize;
                            let next = n_i * n + n_j;
                            if n_i >= n || n_j >= n {
                                continue;
                            }

                            let next_door = match next_door {
                                Door::Bottom => Door::Top,
                                Door::Top => Door::Bottom,
                                Door::Left => Door::Right,
                                Door::Right => Door::Left,
                            };

                            if let Some(&prev_cost) = seen.get(&(next * 4 + next_door as usize))
                                && prev_cost <= next_cost
                            {
                                continue;
                            }

                            seen.insert(next * 4 + next_door as usize, next_cost);
                            heap.push(Reverse((next_cost, next, next_door)));
                        }
                    }
                }

                new_node_steps.insert(primary_room_id, room_steps);
            }

            std::mem::swap(&mut node_steps, &mut new_node_steps);
        }

        let graph = &recursive_graph[&b'T'];
        let start_door = Door::Left;
        let start_coord = to_coord(start_door, n);
        heap.clear();
        heap.push(Reverse((0i64, start_coord, start_door)));
        seen.clear();
        seen.insert(start_coord * 4 + start_door as usize, 0i64);
        let target = (to_coord(Door::Right, n), Door::Right);

        while let Some(Reverse((curr_cost, flat_i, door))) = heap.pop() {
            if let Some(&prev_cost) = seen.get(&(flat_i * 4 + door as usize))
                && prev_cost < curr_cost
            {
                continue;
            }

            if (flat_i, door) == target {
                return Ok(curr_cost.to_string());
            }

            let subgraph = &node_steps[&graph.as_bytes()[flat_i]];
            let i = flat_i / n;
            let j = flat_i % n;

            let graph = if let Some(graph) = subgraph.get(&door) {
                graph
            } else {
                continue;
            };

            for &(next_door, cost) in graph {
                let next_cost = curr_cost + cost;

                if (flat_i, next_door) == target {
                    let next = flat_i;
                    if let Some(&prev_cost) = seen.get(&(next * 4 + next_door as usize))
                        && prev_cost <= next_cost
                    {
                        continue;
                    }

                    seen.insert(next * 4 + next_door as usize, next_cost);
                    heap.push(Reverse((next_cost, next, next_door)));
                    continue;
                }

                let next_cost = next_cost + 1;

                let (d_i, d_j) = match next_door {
                    Door::Bottom => (1, 0),
                    Door::Top => (-1, 0),
                    Door::Left => (0, -1),
                    Door::Right => (0, 1),
                };

                let n_i = i as isize + d_i;
                let n_j = j as isize + d_j;
                if n_i < 0 || n_j < 0 {
                    continue;
                }

                let n_i = n_i as usize;
                let n_j = n_j as usize;
                let next = n_i * n + n_j;
                if n_i >= n || n_j >= n {
                    continue;
                }

                let next_door = match next_door {
                    Door::Bottom => Door::Top,
                    Door::Top => Door::Bottom,
                    Door::Left => Door::Right,
                    Door::Right => Door::Left,
                };

                if let Some(&prev_cost) = seen.get(&(next * 4 + next_door as usize))
                    && prev_cost <= next_cost
                {
                    continue;
                }

                seen.insert(next * 4 + next_door as usize, next_cost);
                heap.push(Reverse((next_cost, next, next_door)));
            }
        }

        Err(Error::InputFileError(InputFileError::InvalidInput(
            "Could not find answer.".to_string(),
        )))
    }

    fn part_2(&mut self) -> Result<String> {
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
            Room \"T\":

            92tt9
            2929t
            TTt2T
            ttt29
            99t9t

            ##.##
            ##..#
            ..#..
            #...#
            ##.##


            Room \"t\":

            t9tt9
            9t2tt
            t9t9t
            tt22t
            9tt29

            ##.##
            ##..#
            ..#..
            #..##
            ##.##


            Room \"9\":

            92229
            ttt9t
            t2ttt
            t9t29
            9tt9t

            ##.##
            ###.#
            ..#..
            #.###
            ##.##


            Room \"2\":

            92299
            222t2
            222t2
            9t222
            29229

            ##.##
            #..##
            ..#..
            ##..#
            ##.##
        "),
        "19472200"
    )]
    fn test_part_1(#[case] input: &str, #[case] expected: &str) {
        let reader = io::Cursor::new(input);
        let mut solver = Solver::new(reader);

        let result = solver.part_1().expect("Solver should not fail.");

        assert_eq!(expected, result);
    }
}
