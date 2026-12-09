mod puzzle_input;
mod solve;
mod puzzles {
    pub mod day1;
}

use solve::Solve;
use std::{env, error::Error};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();

    let (day, part, input_file_path) = puzzle_input::parse(&args)?;

    println!("Running solution to {day}, {part} with input from {input_file_path}");

    println!("Solution: {}", day.solve(part, input_file_path)?);
    Ok(())
}
