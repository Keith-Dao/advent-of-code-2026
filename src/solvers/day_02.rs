//! The day 2 solver.

use super::Result;
use std::io::BufRead;

const WAYPOINT_CYCLE: &str = "roygbv";
const ALPHABET_SIZE: usize = 26;
const MISSING_VALUE: usize = usize::MAX;
const WAYPOINT_TO_ORDER: [usize; ALPHABET_SIZE] = {
    let mut mapping = [MISSING_VALUE; 26];

    let mut i = 0;
    while i < WAYPOINT_CYCLE.len() {
        let j = (WAYPOINT_CYCLE.as_bytes()[i] - b'a') as usize;
        mapping[j] = i;
        i += 1;
    }

    mapping
};

/// Convert a waypoint to to its order in the cycle.
const fn get_order(waypoint: char) -> usize {
    let waypoint = waypoint as u8;
    assert!(
        b'a' <= waypoint && waypoint <= b'z',
        "Waypoint must be a lowercase alphabet.",
    );

    let order = WAYPOINT_TO_ORDER[(waypoint - b'a') as usize];
    assert!(order != MISSING_VALUE, "Waypoint is not valid.");

    order
}

/// Gets the distance between the source waypoint's order and the next destination waypoint's order.
///
/// If source and destination is the same, the distance will be the full waypoint cycle.
const fn get_distance(source: usize, mut destination: usize) -> usize {
    if destination <= source {
        destination += WAYPOINT_CYCLE.len();
    }

    destination - source
}

/// Day 2 solver.
pub struct Solver;

impl super::Solver for Solver {
    fn day() -> u8 {
        2
    }

    fn part_1<R: BufRead>(reader: &mut R) -> Result<i32> {
        let line = reader.lines().next().expect("Input has one line.")?;

        let mut result = 0;
        let mut current = get_order('r');
        for c in line.chars() {
            let target = get_order(c);
            result += get_distance(current, target);
            current = target;
        }

        Ok(result as _)
    }

    fn part_2<R: BufRead>(reader: &mut R) -> Result<i32> {
        let line = reader.lines().next().expect("Input has one line.")?;

        let mut seen_waypoints = 0usize;
        let mut result = 0;
        for c in line.chars() {
            let order = get_order(c);
            let mask = 1 << order;
            if seen_waypoints & mask != 0 {
                result += WAYPOINT_CYCLE.len();
            } else {
                seen_waypoints |= mask;
            }
        }

        let mut current = get_order('r');
        for target in (1..=WAYPOINT_CYCLE.len()).rev() {
            let target = target % WAYPOINT_CYCLE.len();
            if seen_waypoints & (1 << target) == 0 {
                continue;
            }

            result += get_distance(current, target);
            current = target;
        }

        Ok(result as _)
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;
    use std::io;

    use crate::solvers::Solver as _;

    use super::*;

    #[rstest]
    #[case("obbvb", 16)]
    #[case("roygbv", 11)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    fn test_part_1(#[case] input: &str, #[case] expected: i32) {
        let mut reader = io::Cursor::new(input);

        let result = Solver::part_1(&mut reader).expect("Solver should not fail.");
        assert_eq!(expected, result);
    }

    #[rstest]
    #[case("rybryb", 32)]
    #[case("vrvbvg", 33)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    fn test_part_2(#[case] input: &str, #[case] expected: i32) {
        let mut reader = io::Cursor::new(input);

        let result = Solver::part_2(&mut reader).expect("Solver should not fail.");
        assert_eq!(expected, result);
    }
}
