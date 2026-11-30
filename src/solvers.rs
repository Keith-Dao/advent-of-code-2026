//! Solver infrastructure.

pub mod day_01;
pub mod day_02;
pub mod day_03;
pub mod day_04;
pub mod day_05;
pub mod day_06;
pub mod day_07;
pub mod day_08;
pub mod day_09;
pub mod day_10;
pub mod day_11;
pub mod day_12;

/// Base trait implemented by each day's solver.
pub trait Solver {
    /// Returns the day being solved.
    fn day() -> u8;

    /// Solves part 1 of the puzzle.
    fn part_1() -> i32;

    /// Solves part 2 of the puzzle.
    fn part_2() -> i32;
}

/// Possible errors encountered when running solvers.
#[derive(Debug)]
pub enum Error {
    /// The specified day does not exist or has not been implemented.
    InvalidDay(u8),
}

/// Runs both parts of a given solver and prints the results.
pub fn full_solve<T: Solver>() {
    println!("Day: {}", T::day());
    println!("Part 1: {}", T::part_1());
    println!("Part 2: {}", T::part_2());
}

/// Registry of all available day solvers.
const SOLVERS: &[fn() -> ()] = &[
    full_solve::<day_01::Solver>,
    full_solve::<day_02::Solver>,
    full_solve::<day_03::Solver>,
    full_solve::<day_04::Solver>,
    full_solve::<day_05::Solver>,
    full_solve::<day_06::Solver>,
    full_solve::<day_07::Solver>,
    full_solve::<day_08::Solver>,
    full_solve::<day_09::Solver>,
    full_solve::<day_10::Solver>,
    full_solve::<day_11::Solver>,
    full_solve::<day_12::Solver>,
];

/// Runs the solver for the specified `day`.
///
/// # Errors
///
/// Returns `Error::InvalidDay` if the day is 0 or exceeds the number of implemented days.
///
/// # Examples
///
/// ```
/// use advent_of_code_2026::solvers;
///
/// let run_result = solvers::run(1);
/// assert!(matches!(run_result, Ok(())));
/// ```
///
/// ```
/// use advent_of_code_2026::solvers;
///
/// let run_result = solvers::run(0);
/// let expected_error = solvers::Error::InvalidDay(0);
/// assert!(matches!(run_result, Err(expected_error)));
/// ```
pub fn run(day: u8) -> Result<(), Error> {
    if day == 0 || (day as usize) > SOLVERS.len() {
        return Err(Error::InvalidDay(day));
    }

    SOLVERS[(day - 1) as usize]();
    Ok(())
}

/// Runs all available solvers sequentially.
///
/// # Examples
///
/// ```
/// use advent_of_code_2026::solvers;
///
/// solvers::run_all();
/// ```
pub fn run_all() {
    for solver in SOLVERS.iter() {
        solver();
    }
}
