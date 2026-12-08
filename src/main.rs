use std::env;

mod puzzle_input;

fn main() {
    let args: Vec<String> = env::args().collect();

    let (day, input_file) = match puzzle_input::parse(&args) {
        Ok(o) => o,
        Err(e) => {
            println!("{}", e);
            return;
        }
    };

    println!("Running solution to {} with input from {}", day, input_file);
}
