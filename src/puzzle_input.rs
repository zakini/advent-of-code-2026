use std::fmt;

pub enum PuzzleDay {
    Day1,
}

pub enum PuzzlePart {
    Part1,
    Part2
}

impl fmt::Display for PuzzleDay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let self_string = match self {
            PuzzleDay::Day1 => "day 1",
        };
        write!(f, "{}", self_string)
    }
}

impl fmt::Display for PuzzlePart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let self_string = match self {
            PuzzlePart::Part1 => "part 1",
            PuzzlePart::Part2 => "part 2",
        };
        write!(f, "{}", self_string)
    }
}

fn usage(args: &Vec<String>) -> String {
    format!("{} day input_file", args[0])
}

// TODO implement a parse-able trait instead
pub fn parse(args: &Vec<String>) -> Result<(PuzzleDay, PuzzlePart, &str), String> {
    if args.len() < 3 {
        return Err(usage(&args))
    }

    let (day, part) = match args[1].as_str() {
        "day1-1" => (PuzzleDay::Day1, PuzzlePart::Part1),
        "day1-2" => (PuzzleDay::Day1, PuzzlePart::Part2),
        _ => return Err(String::from("Invalid day / part"))
    };

    let input_file = args[2].as_str();

    Ok((day, part, input_file))
}
