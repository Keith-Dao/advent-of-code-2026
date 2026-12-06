//! Solver infrastructure.

use std::fs::File;
use std::io::{self, BufRead, BufReader, Seek, SeekFrom};
use std::num::ParseIntError;
use std::path::Path;
use std::result;

mod day_01;
mod day_02;
mod day_03;
mod day_04;
mod day_05;
mod day_06;
mod day_07;
mod day_08;
mod day_09;
mod day_10;
mod day_11;
mod day_12;

/// Possible errors encountered when parsing inputs.
#[derive(Debug)]
pub enum InputFileError {
    /// IO errors encountered when parsing.
    IOError(io::Error),

    /// Integer parsing errors.
    IntParseError(ParseIntError),

    /// Generic input file errors.
    InvalidInput(String),
}

impl From<io::Error> for InputFileError {
    /// Converts [`io::Error`] to an [`InputFileError::IOError`].
    fn from(error: io::Error) -> Self {
        InputFileError::IOError(error)
    }
}

impl From<ParseIntError> for InputFileError {
    /// Converts [`ParseIntError`] to an [`InputFileError::IntParseError`].
    fn from(error: ParseIntError) -> Self {
        InputFileError::IntParseError(error)
    }
}

impl From<&str> for InputFileError {
    /// Converts a generic error message to an [`InputFileError::InvalidInput`].
    fn from(error_message: &str) -> Self {
        InputFileError::InvalidInput(error_message.to_string())
    }
}

/// The result type for input file parsing.
pub type InputFileResult<T> = result::Result<T, InputFileError>;

/// Possible errors encountered when running solvers.
#[derive(Debug)]
pub enum Error {
    /// The specified day does not exist or has not been implemented.
    InvalidDay(u8),

    /// Input file errors.
    InputFileError(InputFileError),
}

impl From<InputFileError> for Error {
    /// Wraps [`InputFileError`] into a [`Error`].
    fn from(error: InputFileError) -> Self {
        Error::InputFileError(error)
    }
}

/// The result type for solvers.
type Result<T> = result::Result<T, Error>;

/// Base trait implemented by each day's solver.
pub trait Solver {
    /// Returns the day being solved.
    fn day() -> u8;

    /// Solves part 1 of the puzzle.
    fn part_1<R: BufRead>(reader: &mut R) -> Result<String>;

    /// Solves part 2 of the puzzle.
    fn part_2<R: BufRead>(reader: &mut R) -> Result<String>;
}

/// Runs both parts of a given solver and prints the results using the input file in `input_dir`.
///
/// The input for a given day must be named `"day_{day_num}.txt"`, where `day_num` is the day number left padded with 0
/// to two characters. For example, day one will be `"day_01.txt"` and day ten will be `"day_10.txt"`.
pub fn full_solve<T: Solver>(input_dir: &Path) -> Result<()> {
    let day = T::day();
    println!("Day: {}", day);

    let input_path = input_dir.join(format!("day_{day:0>2}.txt"));

    let file = File::open(&input_path).map_err(InputFileError::from)?;
    let mut reader = BufReader::new(file);
    println!("Part 1: {}", T::part_1(&mut reader)?);

    reader
        .seek(SeekFrom::Start(0))
        .map_err(InputFileError::from)?;
    println!("Part 2: {}", T::part_2(&mut reader)?);

    Ok(())
}

/// Registry of all available day solvers.
const SOLVERS: &[fn(&Path) -> Result<()>] = &[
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

/// Runs the solver for the specified `day` using the inputs from `input_dir`.
///
/// See [full_solve] for input requirements.
///
/// # Errors
///
/// Returns `Error::InvalidDay` if the day is 0 or exceeds the number of implemented days.
///
/// # Examples
///
/// ```no_run
/// # use advent_of_code_2026::solvers::run;
/// # use std::env::temp_dir;
/// # let input_dir = temp_dir();
/// #
/// let run_result = run(1, &input_dir);
/// assert!(run_result.is_ok());
/// ```
///
/// ```
/// # use advent_of_code_2026::solvers::{run, Error};
/// # use std::env::temp_dir;
/// # let input_dir = temp_dir();
/// #
/// let run_result = run(0, &input_dir);
/// let expected_error = Error::InvalidDay(0);
/// assert!(matches!(run_result, Err(expected_error)));
/// ```
pub fn run(day: u8, input_dir: &Path) -> Result<()> {
    if day == 0 || (day as usize) > SOLVERS.len() {
        return Err(Error::InvalidDay(day));
    }

    SOLVERS[(day - 1) as usize](input_dir)?;
    Ok(())
}

/// Runs all available solvers sequentially using the inputs from `input_dir`.
///
/// See [full_solve] for input requirements.
///
/// # Examples
///
/// ```
/// # use advent_of_code_2026::solvers::run_all;
/// # use std::env::temp_dir;
/// # let input_dir = temp_dir();
/// #
/// run_all(&input_dir);
/// ```
pub fn run_all(input_dir: &Path) {
    for solver in SOLVERS.iter() {
        match solver(input_dir) {
            Err(err) => println!("Failed due to: {err:?}"),
            _ => (),
        };
    }
}
