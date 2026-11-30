# Advent of Code 2026

Solutions for [Advent of Code 2026](https://adventofcode.com/2026) implemented in Rust as a library crate with a companion CLI binary.

## Project Structure

- `src/lib.rs`: Library entry point exposing the `solvers` module.
- `src/solvers.rs`: Core `Solver` trait definition, error handling, and dispatcher for running individual days or all days.
- `src/solvers/day_01.rs` … `day_12.rs`: Individual day solution modules implementing the `Solver` trait.
- `src/main.rs`: CLI binary entry point that invokes solvers via the library API.

## Running Solutions

To run all implemented days:

```sh
cargo run
```

To run tests and doctests:

```sh
cargo test
```

To implement new solvers or run specific days programmatically, refer to `src/solvers.rs` and the individual day modules under `src/solvers/`.
