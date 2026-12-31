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
enum Exit {
    Top,
    Right,
    Bottom,
    Left,
}

impl Exit {
    const EXITS: [Exit; 4] = [Exit::Top, Exit::Right, Exit::Bottom, Exit::Left];

    fn to_grid_index(&self, n: usize) -> usize {
        match self {
            Exit::Top => n / 2,
            Exit::Right => n / 2 * n + n - 1,
            Exit::Bottom => (n - 1) * n + n / 2,
            Exit::Left => n / 2 * n,
        }
    }

    fn to_order(&self) -> usize {
        match self {
            Exit::Top => 0,
            Exit::Right => 1,
            Exit::Bottom => 2,
            Exit::Left => 3,
        }
    }

    fn get_exit_coordinate_change(&self) -> (isize, isize) {
        match self {
            Exit::Top => (-1, 0),
            Exit::Right => (0, 1),
            Exit::Bottom => (1, 0),
            Exit::Left => (0, -1),
        }
    }

    fn get_opposite(&self) -> Self {
        match self {
            Exit::Top => Exit::Bottom,
            Exit::Right => Exit::Left,
            Exit::Bottom => Exit::Top,
            Exit::Left => Exit::Right,
        }
    }
}

impl TryFrom<usize> for Exit {
    type Error = InputFileError;

    fn try_from(value: usize) -> InputFileResult<Self> {
        match value {
            0 => Ok(Exit::Top),
            1 => Ok(Exit::Right),
            2 => Ok(Exit::Bottom),
            3 => Ok(Exit::Left),
            _ => Err(InputFileError::InvalidInput(
                "Invalid exit type.".to_string(),
            )),
        }
    }
}

struct ExitCostMatrix {
    cost: [i64; Exit::EXITS.len() * Exit::EXITS.len()],
}

impl ExitCostMatrix {
    const SENTINEL: i64 = -1;

    fn new() -> Self {
        Self {
            cost: [Self::SENTINEL; _],
        }
    }

    fn insert(&mut self, i: Exit, j: Exit, cost: i64) {
        let i = i.to_order();
        let j = j.to_order();
        self.cost[i * Exit::EXITS.len() + j] = cost;
        self.cost[j * Exit::EXITS.len() + i] = cost;
    }

    fn iterate_other_exits(&self, source: Exit) -> impl Iterator<Item = (Exit, i64)> {
        let offset = source.to_order() * Exit::EXITS.len();
        Exit::EXITS
            .into_iter()
            .enumerate()
            .filter(move |&(i, _)| self.cost[offset + i] != Self::SENTINEL)
            .map(move |(i, exit)| (exit, self.cost[offset + i]))
    }
}

fn encode_state(i: usize, exit: Exit) -> usize {
    i * Exit::EXITS.len() + exit.to_order()
}

fn decode_state(state: usize) -> (usize, Exit) {
    (
        state / Exit::EXITS.len(),
        Exit::EXITS[state % Exit::EXITS.len()],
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

#[inline]
fn get_mundane_exit_costs(
    queue: &mut VecDeque<usize>,
    seen: &mut Vec<bool>,
    mundane_graph: &String,
    exit_order: &Vec<Option<Exit>>,
    n: usize,
) -> ExitCostMatrix {
    let mut exit_costs = ExitCostMatrix::new();

    for start_exit in Exit::EXITS {
        let start_coord = start_exit.to_grid_index(n);

        queue.clear();
        queue.push_back(start_coord);

        seen.fill(false);
        seen[start_coord] = true;

        let mut steps = 0;
        let mut remaining_targets = Exit::EXITS.len() - 1 - start_exit.to_order();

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

                    if seen[next] || mundane_graph.as_bytes()[next] == WALL {
                        continue;
                    }

                    seen[next] = true;
                    if let Some(next_exit) = exit_order[next]
                        && start_exit < next_exit
                    {
                        remaining_targets -= 1;
                        exit_costs.insert(start_exit, next_exit, steps);

                        // All mundane rooms only have one opening in the middle of each
                        // side. Thus, there is never a case where there is a shortest path
                        // that crosses an exit that is not the target exit.
                        continue;
                    }

                    queue.push_back(next);
                }
            }
        }
    }

    exit_costs
}

// Get the exit target counts for each room.
//
// Note:
//
// The recursive graph maintains its exit point relations throughout all recursions.Additionally,
// some exit points can never be connected to each other. Pre-compute the number of connected exit
// points to early stop when all costs have been determined.
#[inline]
fn get_room_exit_target_counts(
    recursive_graph: &ByteMap<String>,
    room_exit_costs: &ByteMap<ExitCostMatrix>,
    n: usize,
) -> ByteMap<[usize; 4]> {
    let mut uf = UnionFind::new(n * n * Exit::EXITS.len());
    let mut room_exit_target_counts = ByteMap::new();

    for (room_id, graph) in recursive_graph.iter() {
        uf.clear();

        for flat_i in 0..(n * n) {
            let i = flat_i / n;
            let j = flat_i % n;

            for exit in Exit::EXITS {
                let current_state = encode_state(flat_i, exit);

                for (next_exit, _) in
                    room_exit_costs[graph.as_bytes()[flat_i]].iterate_other_exits(exit)
                {
                    if next_exit <= exit {
                        continue;
                    }

                    let next_state = encode_state(flat_i, next_exit);
                    uf.union(current_state, next_state);
                }

                let (d_i, d_j) = exit.get_exit_coordinate_change();
                let next = if let (Some(n_i), Some(n_j)) =
                    (i.checked_add_signed(d_i), j.checked_add_signed(d_j))
                    && n_i < n
                    && n_j < n
                {
                    n_i * n + n_j
                } else {
                    continue;
                };

                let next_exit = exit.get_opposite();
                let next_state = encode_state(next, next_exit);
                uf.union(current_state, next_state);
            }
        }

        let mut target_counts = [0; Exit::EXITS.len()];
        for start_exit in Exit::EXITS {
            let current_state = encode_state(start_exit.to_grid_index(n), start_exit);
            target_counts[start_exit.to_order()] = Exit::EXITS[start_exit.to_order() + 1..]
                .into_iter()
                .filter(|&&exit| {
                    let next_state = encode_state(exit.to_grid_index(n), exit);
                    uf.find(current_state) == uf.find(next_state)
                })
                .count();
        }

        room_exit_target_counts.insert(room_id, target_counts);
    }

    room_exit_target_counts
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
        let mut queue = VecDeque::new();
        let mut room_exit_costs = ByteMap::new();
        let n;
        let mut exit_order;
        let mut seen;

        {
            let room = parse_one_room(&mut self.reader, &mut buffer)?.ok_or_else(|| {
                InputFileError::InvalidInput("Missing room from input.".to_string())
            })?;

            n = room.width;
            recursive_graph.insert(room.name, room.recursive_graph);

            exit_order = vec![None; n * n * Exit::EXITS.len()];
            for exit in Exit::EXITS {
                exit_order[exit.to_grid_index(n)] = Some(exit);
            }
            seen = vec![false; n * n];

            room_exit_costs.insert(
                room.name,
                get_mundane_exit_costs(&mut queue, &mut seen, &room.mundane_graph, &exit_order, n),
            );
        }

        while let Some(room) = parse_one_room(&mut self.reader, &mut buffer)? {
            recursive_graph.insert(room.name, room.recursive_graph);
            room_exit_costs.insert(
                room.name,
                get_mundane_exit_costs(&mut queue, &mut seen, &room.mundane_graph, &exit_order, n),
            );
        }

        let room_exit_target_counts =
            get_room_exit_target_counts(&recursive_graph, &room_exit_costs, n);

        let mut heap = BinaryHeap::new();
        let mut new_room_exit_costs = ByteMap::new();
        let mut seen = vec![i64::MAX; n * n * Exit::EXITS.len()];
        for exit in Exit::EXITS {
            exit_order[exit.to_grid_index(n)] = None;
        }
        for exit in Exit::EXITS {
            exit_order[encode_state(exit.to_grid_index(n), exit)] = Some(exit);
        }

        for _ in 0..8 {
            new_room_exit_costs.clear();

            for (room_id, graph) in recursive_graph.iter() {
                let mut exit_costs = ExitCostMatrix::new();

                for start_exit in Exit::EXITS {
                    let start_coord = start_exit.to_grid_index(n);
                    let start = encode_state(start_coord, start_exit);

                    heap.clear();
                    heap.push(Reverse((0i64, start)));
                    seen.fill(i64::MAX);
                    seen[start] = 0;
                    let mut remaining_targets =
                        room_exit_target_counts[room_id][start_exit.to_order()];

                    while let Some(Reverse((curr_cost, state))) = heap.pop()
                        && remaining_targets > 0
                    {
                        if seen[state] < curr_cost {
                            continue;
                        }

                        let (flat_i, exit) = decode_state(state);

                        if let Some(next_exit) = exit_order[state]
                            && start_exit < next_exit
                        {
                            remaining_targets -= 1;
                            exit_costs.insert(start_exit, next_exit, curr_cost);

                            // Similar to the mundane graph, there wont be a shortest path that
                            // passes through an exit that is not the target.
                            continue;
                        }

                        let i = flat_i / n;
                        let j = flat_i % n;

                        for (next_exit, cost) in
                            room_exit_costs[graph.as_bytes()[flat_i]].iterate_other_exits(exit)
                        {
                            let next_cost = curr_cost + cost;
                            let next_state = encode_state(flat_i, next_exit);

                            if let Some(next_exit) = exit_order[next_state]
                                && start_exit < next_exit
                            {
                                if seen[next_state] <= next_cost {
                                    continue;
                                }

                                seen[next_state] = next_cost;
                                heap.push(Reverse((next_cost, next_state)));
                                continue;
                            }

                            let next_cost = next_cost + 1;

                            let (d_i, d_j) = next_exit.get_exit_coordinate_change();
                            let next = if let (Some(n_i), Some(n_j)) =
                                (i.checked_add_signed(d_i), j.checked_add_signed(d_j))
                                && n_i < n
                                && n_j < n
                            {
                                n_i * n + n_j
                            } else {
                                continue;
                            };

                            let next_exit = next_exit.get_opposite();
                            let next_state = encode_state(next, next_exit);
                            if seen[next_state] <= next_cost {
                                continue;
                            }

                            seen[next_state] = next_cost;
                            heap.push(Reverse((next_cost, next_state)));
                        }
                    }
                }

                new_room_exit_costs.insert(room_id, exit_costs);
            }

            std::mem::swap(&mut room_exit_costs, &mut new_room_exit_costs);
        }

        let graph = &recursive_graph[b'T'];
        let start_exit = Exit::Left;
        let start_coord = start_exit.to_grid_index(n);
        let start = encode_state(start_coord, start_exit);
        heap.clear();
        heap.push(Reverse((0i64, start)));
        seen.fill(i64::MAX);
        seen[start] = 0i64;
        let target = encode_state(Exit::Right.to_grid_index(n), Exit::Right);

        while let Some(Reverse((curr_cost, state))) = heap.pop() {
            if seen[state] < curr_cost {
                continue;
            }

            if state == target {
                return Ok(curr_cost.to_string());
            }

            let (flat_i, exit) = decode_state(state);

            let i = flat_i / n;
            let j = flat_i % n;

            for (next_exit, cost) in
                room_exit_costs[graph.as_bytes()[flat_i]].iterate_other_exits(exit)
            {
                let next_cost = curr_cost + cost;
                let next_state = encode_state(flat_i, next_exit);

                if next_state == target {
                    if seen[next_state] <= next_cost {
                        continue;
                    }

                    seen[next_state] = next_cost;
                    heap.push(Reverse((next_cost, next_state)));
                    continue;
                }

                let next_cost = next_cost + 1;

                let (d_i, d_j) = next_exit.get_exit_coordinate_change();
                let next = if let (Some(n_i), Some(n_j)) =
                    (i.checked_add_signed(d_i), j.checked_add_signed(d_j))
                    && n_i < n
                    && n_j < n
                {
                    n_i * n + n_j
                } else {
                    continue;
                };

                let next_exit = next_exit.get_opposite();
                let next_state = encode_state(next, next_exit);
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
