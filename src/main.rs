//! The CLI.

use advent_of_code_2026::solvers;
use clap::Parser;
use std::path::PathBuf;

/// CLI args
#[derive(Parser)]
struct Cli {
    /// The day to run, if provided.
    #[arg(
        short,
        long,
        help = "The day to solve for. If not provided, solve all days."
    )]
    day: Option<u8>,

    /// The directory with the inputs.
    #[arg(
        short,
        long,
        default_value = "./inputs",
        help = "The directory with the inputs."
    )]
    input: PathBuf,
}

/// CLI entrypoint.
fn main() {
    let args = Cli::parse();

    match args.day {
        Some(day) => match solvers::run(day, &args.input) {
            Err(solvers::Error::InvalidDay(day)) => {
                eprintln!("error: Day {day} does not have a solver.");
                std::process::exit(1);
            }
            Err(error) => {
                eprintln!("error: The day {day} solver encountered the following error. {error:?}");
                std::process::exit(1);
            }
            Ok(()) => (),
        },
        None => solvers::run_all(&args.input),
    };
}
