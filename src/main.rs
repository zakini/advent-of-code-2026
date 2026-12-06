use std::{env, fmt};

enum DayPart {
    Day1Part1
}

impl fmt::Display for DayPart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let self_string = match self {
            DayPart::Day1Part1 => "day 1, part 1"
        };
        write!(f, "{}", self_string)
    }
}

enum InputType {
    Example,
    Real
}

impl fmt::Display for InputType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let self_string = match self {
            InputType::Example => "example",
            InputType::Real => "real"
        };
        write!(f, "{}", self_string)
    }
}

fn usage(args: &Vec<String>) -> String {
    format!("{} day [example|real]", args[0])
}

fn parse_input(args: &Vec<String>) -> Result<(DayPart, InputType), String> {
    if args.len() < 3 {
        return Err(usage(&args))
    }

    let day = match args[1].as_str() {
        "day1-1" => DayPart::Day1Part1,
        _ => return Err(String::from("Invalid day / part"))
    };

    let input_type = match args[2].as_str() {
        "example" => InputType::Example,
        "real" => InputType::Real,
        _ => return Err(String::from("Invalid input type"))
    };

    Ok((day, input_type))
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let (day, input_type) = match parse_input(&args) {
        Ok(o) => o,
        Err(e) => {
            println!("{}", e);
            return;
        }
    };

    println!("Running solution to {} with {} input", day, input_type)
}
