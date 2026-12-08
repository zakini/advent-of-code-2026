mod puzzle_input;
mod puzzles { pub mod day1; }

use std::{env, error::Error};
use puzzle_input::PuzzleDay;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();

    let (day, part, input_file) = puzzle_input::parse(&args)?;

    println!("Running solution to {} with input from {}", day, input_file);

    let result = match day {
        PuzzleDay::Day1 => puzzles::day1::solve(part, input_file)
    }?;

    println!("Solution: {result}");
    Ok(())
}
