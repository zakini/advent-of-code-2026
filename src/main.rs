mod puzzle_input;

use std::{env, error::Error};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();

    let (day, input_file) = puzzle_input::parse(&args)?;

    println!("Running solution to {} with input from {}", day, input_file);
    Ok(())
}
