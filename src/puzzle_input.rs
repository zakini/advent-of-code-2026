use std::{fmt, str};

pub enum PuzzleDay {
    Day1,
    Day2,
    Day3,
    Day4,
}

impl fmt::Display for PuzzleDay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let self_string = match self {
            PuzzleDay::Day1 => "day 1",
            PuzzleDay::Day2 => "day 2",
            PuzzleDay::Day3 => "day 3",
            PuzzleDay::Day4 => "day 4",
        };
        write!(f, "{}", self_string)
    }
}

impl str::FromStr for PuzzleDay {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "day1" => Ok(PuzzleDay::Day1),
            "day2" => Ok(PuzzleDay::Day2),
            "day3" => Ok(PuzzleDay::Day3),
            "day4" => Ok(PuzzleDay::Day4),
            _ => Err(String::from("Invalid day")),
        }
    }
}

#[derive(PartialEq, Eq)]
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

fn usage(args: &[String]) -> String {
    format!("{} day input_file", args[0])
}

pub fn parse(args: &[String]) -> Result<(PuzzleDay, PuzzlePart, &str), String> {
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
