//! The day 12 solver.

use super::{Error, InputFileError, InputFileResult, Result};
use hash::UsizeHashMap;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};
use std::io::{BufRead, Seek, SeekFrom};
use std::ops::Index;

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

struct U8Map<V> {
    keys: [usize; 256],
    values: Vec<V>,
}

impl<V> U8Map<V> {
    fn new() -> Self {
        Self {
            keys: [usize::MAX; 256],
            values: Vec::new(),
        }
    }

    fn insert(&mut self, key: u8, value: V) {
        let i = key as usize;
        if self.keys[i] == usize::MAX {
            self.keys[i] = self.values.len();
            self.values.push(value);
            return;
        }

        self.values[self.keys[i]] = value;
    }

    fn clear(&mut self) {
        self.keys.fill(usize::MAX);
        self.values.clear();
    }

    fn iter(&self) -> impl Iterator<Item = (u8, &V)> {
        self.keys
            .iter()
            .enumerate()
            .filter(|&(_, &j)| j != usize::MAX)
            .map(|(i, &j)| (i as u8, &self.values[j]))
    }
}

impl<V> Index<u8> for U8Map<V> {
    type Output = V;

    fn index(&self, index: u8) -> &Self::Output {
        let i = index as usize;
        &self.values[self.keys[i]]
    }
}

#[derive(Debug, PartialEq, Hash, Eq, Clone, Copy, PartialOrd, Ord)]
enum Door {
    Top = 0,
    Right = 1,
    Bottom = 2,
    Left = 3,
}

impl Door {
    const DOORS: [Door; 4] = [Door::Top, Door::Right, Door::Bottom, Door::Left];

    fn to_grid_index(&self, n: usize) -> usize {
        match self {
            Door::Top => n / 2,
            Door::Right => n / 2 * n + n - 1,
            Door::Bottom => (n - 1) * n + n / 2,
            Door::Left => n / 2 * n,
        }
    }

    fn to_index(&self) -> usize {
        match self {
            Door::Top => 0,
            Door::Right => 1,
            Door::Bottom => 2,
            Door::Left => 3,
        }
    }
}

impl TryFrom<usize> for Door {
    type Error = InputFileError;

    fn try_from(value: usize) -> InputFileResult<Self> {
        match value {
            0 => Ok(Door::Top),
            1 => Ok(Door::Right),
            2 => Ok(Door::Bottom),
            3 => Ok(Door::Left),
            _ => Err(InputFileError::InvalidInput(
                "Invalid door type.".to_string(),
            )),
        }
    }
}

struct DoorToDoorMap {
    cost: [i64; 4 * 4],
}

impl DoorToDoorMap {
    const SENTINEL: i64 = -1;

    fn new() -> Self {
        Self {
            cost: [Self::SENTINEL; _],
        }
    }

    fn insert(&mut self, door_a: Door, door_b: Door, cost: i64) {
        let i = door_a.to_index();
        let j = door_b.to_index();
        self.cost[i * 4 + j] = cost;
        self.cost[j * 4 + i] = cost;
    }

    fn iter_doors(&self, source_door: Door) -> impl Iterator<Item = (Door, i64)> {
        let offset = source_door.to_index() * 4;
        Door::DOORS
            .into_iter()
            .enumerate()
            .filter(move |&(i, _)| self.cost[offset + i] != Self::SENTINEL)
            .map(move |(i, door)| (door, self.cost[offset + i]))
    }
}

fn flatten_index_and_door(i: usize, door: Door) -> usize {
    i * Door::DOORS.len() + door.to_index()
}

fn unflatten_index_and_door(state: usize) -> (usize, Door) {
    (
        state / Door::DOORS.len(),
        Door::DOORS[state % Door::DOORS.len()],
    )
}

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

const WALL: u8 = b'#';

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
        let mut recursive_graph = U8Map::new();
        let mut mundane_graph = U8Map::new();
        let mut n = 0;

        while let Some(room) = parse_one_room(&mut self.reader, &mut buffer)? {
            recursive_graph.insert(room.name, room.recursive_graph);
            mundane_graph.insert(room.name, room.mundane_graph);
            n = room.width;
        }

        let mut node_steps = U8Map::new();
        let mut seen = vec![false; n * n];
        let mut target_doors = vec![Door::DOORS[0]; n * n];
        for door in Door::DOORS {
            target_doors[door.to_grid_index(n)] = door;
        }

        for (room_id, graph) in mundane_graph.iter() {
            let mut room_steps = DoorToDoorMap::new();
            for (door_i, start_door) in Door::DOORS.into_iter().enumerate() {
                let start_coord = start_door.to_grid_index(n);

                let mut queue = VecDeque::from([start_coord]);
                seen.fill(false);
                seen[start_coord] = true;
                let mut steps = 0;
                let mut remaining_targets = Door::DOORS.len() - 1 - door_i;

                while remaining_targets > 0 && !queue.is_empty() {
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
                            if n_i >= n || n_j >= n || seen[next] || graph.as_bytes()[next] == WALL
                            {
                                continue;
                            }

                            seen[next] = true;
                            if start_door < target_doors[next] {
                                remaining_targets -= 1;
                                room_steps.insert(start_door, target_doors[next], steps);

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
        let mut new_node_steps = U8Map::new();
        let mut seen = UsizeHashMap::default();
        let mut targets = vec![Door::DOORS[0]; n * n * 4];
        for door in Door::DOORS {
            targets[flatten_index_and_door(door.to_grid_index(n), door)] = door;
        }

        for _ in 0..8 {
            new_node_steps.clear();

            for (primary_room_id, graph) in recursive_graph.iter() {
                let mut room_steps = DoorToDoorMap::new();
                for (door_i, start_door) in Door::DOORS.into_iter().enumerate() {
                    let start_coord = start_door.to_grid_index(n);
                    let start = flatten_index_and_door(start_coord, start_door);

                    heap.clear();
                    heap.push(Reverse((0i64, start)));
                    seen.clear();
                    seen.insert(start, 0i64);
                    let mut remaining_targets = Door::DOORS.len() - 1 - door_i;

                    while let Some(Reverse((curr_cost, state))) = heap.pop()
                        && remaining_targets > 0
                    {
                        if let Some(&prev_cost) = seen.get(&state)
                            && prev_cost < curr_cost
                        {
                            continue;
                        }

                        let (flat_i, door) = unflatten_index_and_door(state);

                        if start_door < targets[state] {
                            remaining_targets -= 1;
                            room_steps.insert(start_door, door, curr_cost);

                            // Similar to the mundane graph, there wont be a shortest path that
                            // passes through an exit door that is not the target.
                            continue;
                        }

                        let subgraph = &node_steps[graph.as_bytes()[flat_i]];
                        let i = flat_i / n;
                        let j = flat_i % n;

                        for (next_door, cost) in subgraph.iter_doors(door) {
                            let next_cost = curr_cost + cost;
                            let next_state = flatten_index_and_door(flat_i, next_door);

                            if start_door < targets[next_state] {
                                if let Some(&prev_cost) = seen.get(&next_state)
                                    && prev_cost <= next_cost
                                {
                                    continue;
                                }

                                seen.insert(next_state, next_cost);
                                heap.push(Reverse((next_cost, next_state)));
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

                            let next_state = flatten_index_and_door(next, next_door);
                            if let Some(&prev_cost) = seen.get(&next_state)
                                && prev_cost <= next_cost
                            {
                                continue;
                            }

                            seen.insert(next_state, next_cost);
                            heap.push(Reverse((next_cost, next_state)));
                        }
                    }
                }

                new_node_steps.insert(primary_room_id, room_steps);
            }

            std::mem::swap(&mut node_steps, &mut new_node_steps);
        }

        let graph = &recursive_graph[b'T'];
        let start_door = Door::Left;
        let start_coord = start_door.to_grid_index(n);
        let start = flatten_index_and_door(start_coord, start_door);
        heap.clear();
        heap.push(Reverse((0i64, start)));
        seen.clear();
        seen.insert(start, 0i64);
        let target = flatten_index_and_door(Door::Right.to_grid_index(n), Door::Right);

        while let Some(Reverse((curr_cost, state))) = heap.pop() {
            if let Some(&prev_cost) = seen.get(&state)
                && prev_cost < curr_cost
            {
                continue;
            }

            if state == target {
                return Ok(curr_cost.to_string());
            }

            let (flat_i, door) = unflatten_index_and_door(state);

            let subgraph = &node_steps[graph.as_bytes()[flat_i]];
            let i = flat_i / n;
            let j = flat_i % n;

            for (next_door, cost) in subgraph.iter_doors(door) {
                let next_cost = curr_cost + cost;
                let next_state = flatten_index_and_door(flat_i, next_door);

                if next_state == target {
                    if let Some(&prev_cost) = seen.get(&next_state)
                        && prev_cost <= next_cost
                    {
                        continue;
                    }

                    seen.insert(next_state, next_cost);
                    heap.push(Reverse((next_cost, next_state)));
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

                let next_state = flatten_index_and_door(next, next_door);
                if let Some(&prev_cost) = seen.get(&next_state)
                    && prev_cost <= next_cost
                {
                    continue;
                }

                seen.insert(next_state, next_cost);
                heap.push(Reverse((next_cost, next_state)));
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
