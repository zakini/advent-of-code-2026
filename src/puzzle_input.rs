use std::{fmt, str};

pub enum PuzzleDay {
    Day1,
}

impl fmt::Display for PuzzleDay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let self_string = match self {
            PuzzleDay::Day1 => "day 1",
        };
        write!(f, "{}", self_string)
    }
}

impl str::FromStr for PuzzleDay {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "day1" => Ok(PuzzleDay::Day1),
            _ => Err(String::from("Invalid day")),
        }
    }
}

pub enum PuzzlePart {
    Part1,
    Part2,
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

impl str::FromStr for PuzzlePart {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "1" => Ok(PuzzlePart::Part1),
            "2" => Ok(PuzzlePart::Part2),
            _ => Err(String::from("Invalid part")),
        }
    }
}

fn usage(args: &Vec<String>) -> String {
    format!("{} day input_file", args[0])
}

pub fn parse(args: &Vec<String>) -> Result<(PuzzleDay, PuzzlePart, &str), String> {
    if args.len() < 3 {
        return Err(usage(args));
    }

    let day_part: Vec<&str> = args[1].split("-").collect();
    if day_part.len() != 2 {
        return Err(usage(args));
    }

    let day = day_part[0].parse::<PuzzleDay>()?;
    let part = day_part[1].parse::<PuzzlePart>()?;
    let input_file = args[2].as_str();

    Ok((day, part, input_file))
}
