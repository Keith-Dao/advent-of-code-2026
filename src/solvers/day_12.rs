//! The day 12 solver.

use super::{Error, InputFileError, InputFileResult, Result};
use byte_map::ByteMap;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};
use std::io::{BufRead, Seek, SeekFrom};
use union_find::UnionFind;

mod byte_map {
    use std::ops::Index;

    pub(super) struct ByteMap<V> {
        keys: Vec<u8>,
        value_index: [usize; 256],
        values: Vec<V>,
    }

    impl<V> ByteMap<V> {
        pub(super) fn new() -> Self {
            Self {
                keys: Vec::with_capacity(256),
                value_index: [usize::MAX; 256],
                values: Vec::new(),
            }
        }

        pub(super) fn insert(&mut self, key: u8, value: V) {
            let i = key as usize;
            if self.value_index[i] != usize::MAX {
                self.values[self.value_index[i]] = value;
                return;
            }

            self.value_index[i] = self.values.len();
            self.values.push(value);
            self.keys.push(key);
        }

        pub(super) fn clear(&mut self) {
            self.keys.clear();
            self.value_index.fill(usize::MAX);
            self.values.clear();
        }

        pub(super) fn iter(&self) -> impl Iterator<Item = (u8, &V)> {
            self.keys
                .iter()
                .map(|&i| (i, &self.values[self.value_index[i as usize]]))
        }
    }

    impl<V> Index<u8> for ByteMap<V> {
        type Output = V;

        fn index(&self, index: u8) -> &Self::Output {
            let i = index as usize;
            &self.values[self.value_index[i]]
        }
    }
}

mod union_find {
    pub(super) struct UnionFind {
        parents: Vec<usize>,
        sizes: Vec<usize>,
    }

    impl UnionFind {
        pub(super) fn new(n: usize) -> Self {
            Self {
                parents: (0..n).collect(),
                sizes: vec![1; n],
            }
        }

        pub(super) fn find(&mut self, mut x: usize) -> usize {
            while x != self.parents[x] {
                self.parents[x] = self.parents[self.parents[x]];
                x = self.parents[x]
            }

            x
        }

        pub(super) fn union(&mut self, x: usize, y: usize) -> bool {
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

            true
        }

        pub(super) fn clear(&mut self) {
            self.sizes.fill(1);
            self.parents.clear();
            self.parents.extend(0..self.sizes.len());
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, PartialOrd, Ord)]
enum Door {
    Top,
    Right,
    Bottom,
    Left,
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

    fn to_order(&self) -> usize {
        match self {
            Door::Top => 0,
            Door::Right => 1,
            Door::Bottom => 2,
            Door::Left => 3,
        }
    }

    fn get_exit_coordinate_change(&self) -> (isize, isize) {
        match self {
            Door::Top => (-1, 0),
            Door::Right => (0, 1),
            Door::Bottom => (1, 0),
            Door::Left => (0, -1),
        }
    }

    fn get_opposite_door(&self) -> Self {
        match self {
            Door::Top => Door::Bottom,
            Door::Right => Door::Left,
            Door::Bottom => Door::Top,
            Door::Left => Door::Right,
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
    cost: [i64; Door::DOORS.len() * Door::DOORS.len()],
}

impl DoorToDoorMap {
    const SENTINEL: i64 = -1;

    fn new() -> Self {
        Self {
            cost: [Self::SENTINEL; _],
        }
    }

    fn insert(&mut self, door_a: Door, door_b: Door, cost: i64) {
        let i = door_a.to_order();
        let j = door_b.to_order();
        self.cost[i * Door::DOORS.len() + j] = cost;
        self.cost[j * Door::DOORS.len() + i] = cost;
    }

    fn iterate_other_doors(&self, source_door: Door) -> impl Iterator<Item = (Door, i64)> {
        let offset = source_door.to_order() * Door::DOORS.len();
        Door::DOORS
            .into_iter()
            .enumerate()
            .filter(move |&(i, _)| self.cost[offset + i] != Self::SENTINEL)
            .map(move |(i, door)| (door, self.cost[offset + i]))
    }
}

fn flatten_index_and_door(i: usize, door: Door) -> usize {
    i * Door::DOORS.len() + door.to_order()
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
        let mut recursive_graph = ByteMap::new();
        let mut mundane_graph = ByteMap::new();
        let mut n = 0;

        while let Some(room) = parse_one_room(&mut self.reader, &mut buffer)? {
            recursive_graph.insert(room.name, room.recursive_graph);
            mundane_graph.insert(room.name, room.mundane_graph);
            n = room.width;
        }

        let mut node_steps = ByteMap::new();
        let mut seen = vec![false; n * n];
        let mut target_doors = vec![None; n * n * Door::DOORS.len()];
        for door in Door::DOORS {
            target_doors[door.to_grid_index(n)] = Some(door);
        }

        for (room_id, graph) in mundane_graph.iter() {
            let mut room_steps = DoorToDoorMap::new();
            for start_door in Door::DOORS {
                let start_coord = start_door.to_grid_index(n);

                let mut queue = VecDeque::from([start_coord]);
                seen.fill(false);
                seen[start_coord] = true;
                let mut steps = 0;
                let mut remaining_targets = Door::DOORS.len() - 1 - start_door.to_order();

                while remaining_targets > 0 && !queue.is_empty() {
                    steps += 1;
                    for _ in 0..queue.len() {
                        let flat_i = queue.pop_front().unwrap();
                        let i = flat_i / n;
                        let j = flat_i % n;

                        for &[d_i, d_j] in [0, 1, 0, -1, 0].array_windows() {
                            let next = if let (Some(n_i), Some(n_j)) =
                                (i.checked_add_signed(d_i), j.checked_add_signed(d_j))
                                && n_i < n
                                && n_j < n
                            {
                                n_i * n + n_j
                            } else {
                                continue;
                            };

                            if seen[next] || graph.as_bytes()[next] == WALL {
                                continue;
                            }

                            seen[next] = true;
                            if let Some(next_door) = target_doors[next]
                                && start_door < next_door
                            {
                                remaining_targets -= 1;
                                room_steps.insert(start_door, next_door, steps);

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
        let mut new_node_steps = ByteMap::new();
        let mut seen = vec![i64::MAX; n * n * Door::DOORS.len()];
        let mut uf = UnionFind::new(seen.len());
        for door in Door::DOORS.into_iter().rev() {
            target_doors[door.to_grid_index(n)] = None;
            target_doors[flatten_index_and_door(door.to_grid_index(n), door)] = Some(door);
        }

        // The recursive graph maintains its exit point relations throughout all recursions.
        // Additionally, some exit points can never be connected to each other. Pre-compute the
        // number of connected exit points to early stop when all costs have been determined.
        let mut available_targets = ByteMap::new();
        for (primary_room_id, graph) in recursive_graph.iter() {
            uf.clear();
            for flat_i in 0..(n * n) {
                let i = flat_i / n;
                let j = flat_i % n;

                for door in Door::DOORS {
                    let current_state = flatten_index_and_door(flat_i, door);

                    for (next_door, _) in
                        node_steps[graph.as_bytes()[flat_i]].iterate_other_doors(door)
                    {
                        if next_door <= door {
                            continue;
                        }

                        let next_state = flatten_index_and_door(flat_i, next_door);
                        uf.union(current_state, next_state);
                    }

                    let (d_i, d_j) = door.get_exit_coordinate_change();
                    let next = if let (Some(n_i), Some(n_j)) =
                        (i.checked_add_signed(d_i), j.checked_add_signed(d_j))
                        && n_i < n
                        && n_j < n
                    {
                        n_i * n + n_j
                    } else {
                        continue;
                    };

                    let next_door = door.get_opposite_door();
                    let next_state = flatten_index_and_door(next, next_door);
                    uf.union(current_state, next_state);
                }
            }

            available_targets.insert(
                primary_room_id,
                Door::DOORS
                    .into_iter()
                    .map(|start_door| {
                        let current_state =
                            flatten_index_and_door(start_door.to_grid_index(n), start_door);
                        Door::DOORS[start_door.to_order() + 1..]
                            .into_iter()
                            .filter(|&&door| {
                                let next_state =
                                    flatten_index_and_door(door.to_grid_index(n), door);
                                uf.find(current_state) == uf.find(next_state)
                            })
                            .count()
                    })
                    .collect::<Vec<_>>(),
            );
        }

        for _ in 0..8 {
            new_node_steps.clear();

            for (primary_room_id, graph) in recursive_graph.iter() {
                let mut room_steps = DoorToDoorMap::new();
                for start_door in Door::DOORS {
                    let start_coord = start_door.to_grid_index(n);
                    let start = flatten_index_and_door(start_coord, start_door);

                    heap.clear();
                    heap.push(Reverse((0i64, start)));
                    seen.fill(i64::MAX);
                    seen[start] = 0;
                    let mut remaining_targets =
                        available_targets[primary_room_id][start_door.to_order()];

                    while let Some(Reverse((curr_cost, state))) = heap.pop()
                        && remaining_targets > 0
                    {
                        if seen[state] < curr_cost {
                            continue;
                        }

                        let (flat_i, door) = unflatten_index_and_door(state);

                        if let Some(next_door) = target_doors[state]
                            && start_door < next_door
                        {
                            remaining_targets -= 1;
                            room_steps.insert(start_door, next_door, curr_cost);

                            // Similar to the mundane graph, there wont be a shortest path that
                            // passes through an exit door that is not the target.
                            continue;
                        }

                        let i = flat_i / n;
                        let j = flat_i % n;

                        for (next_door, cost) in
                            node_steps[graph.as_bytes()[flat_i]].iterate_other_doors(door)
                        {
                            let next_cost = curr_cost + cost;
                            let next_state = flatten_index_and_door(flat_i, next_door);

                            if let Some(next_door) = target_doors[next_state]
                                && start_door < next_door
                            {
                                if seen[next_state] <= next_cost {
                                    continue;
                                }

                                seen[next_state] = next_cost;
                                heap.push(Reverse((next_cost, next_state)));
                                continue;
                            }

                            let next_cost = next_cost + 1;

                            let (d_i, d_j) = next_door.get_exit_coordinate_change();
                            let next = if let (Some(n_i), Some(n_j)) =
                                (i.checked_add_signed(d_i), j.checked_add_signed(d_j))
                                && n_i < n
                                && n_j < n
                            {
                                n_i * n + n_j
                            } else {
                                continue;
                            };

                            let next_door = next_door.get_opposite_door();
                            let next_state = flatten_index_and_door(next, next_door);
                            if seen[next_state] <= next_cost {
                                continue;
                            }

                            seen[next_state] = next_cost;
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
        seen.fill(i64::MAX);
        seen[start] = 0i64;
        let target = flatten_index_and_door(Door::Right.to_grid_index(n), Door::Right);

        while let Some(Reverse((curr_cost, state))) = heap.pop() {
            if seen[state] < curr_cost {
                continue;
            }

            if state == target {
                return Ok(curr_cost.to_string());
            }

            let (flat_i, door) = unflatten_index_and_door(state);

            let i = flat_i / n;
            let j = flat_i % n;

            for (next_door, cost) in node_steps[graph.as_bytes()[flat_i]].iterate_other_doors(door)
            {
                let next_cost = curr_cost + cost;
                let next_state = flatten_index_and_door(flat_i, next_door);

                if next_state == target {
                    if seen[next_state] <= next_cost {
                        continue;
                    }

                    seen[next_state] = next_cost;
                    heap.push(Reverse((next_cost, next_state)));
                    continue;
                }

                let next_cost = next_cost + 1;

                let (d_i, d_j) = next_door.get_exit_coordinate_change();
                let next = if let (Some(n_i), Some(n_j)) =
                    (i.checked_add_signed(d_i), j.checked_add_signed(d_j))
                    && n_i < n
                    && n_j < n
                {
                    n_i * n + n_j
                } else {
                    continue;
                };

                let next_door = next_door.get_opposite_door();
                let next_state = flatten_index_and_door(next, next_door);
                if seen[next_state] <= next_cost {
                    continue;
                }

                seen[next_state] = next_cost;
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
