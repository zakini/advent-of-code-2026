use std::{
    fmt,
    fs::File,
    io::{BufRead, BufReader, Lines},
    str,
};

pub enum PuzzleDay {
    Day1,
    Day2,
    Day3,
    Day4,
    Day5,
    Day6,
    Day7,
}

impl fmt::Display for PuzzleDay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let self_string = match self {
            PuzzleDay::Day1 => "day 1",
            PuzzleDay::Day2 => "day 2",
            PuzzleDay::Day3 => "day 3",
            PuzzleDay::Day4 => "day 4",
            PuzzleDay::Day5 => "day 5",
            PuzzleDay::Day6 => "day 6",
            PuzzleDay::Day7 => "day 7",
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
            "day5" => Ok(PuzzleDay::Day5),
            "day6" => Ok(PuzzleDay::Day6),
            "day7" => Ok(PuzzleDay::Day7),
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

fn usage(args: &[String], msg: Option<String>) -> String {
    let mut str = String::new();

    if let Some(msg_val) = msg {
        str = format!("{msg_val} | ");
    }

    format!("{str}Usage: {} day-part (e.g. day1-1) input_file", args[0])
}

pub fn parse(args: &[String]) -> Result<(PuzzleDay, PuzzlePart, &str), String> {
    if args.len() < 3 {
        return Err(usage(args, None));
    }

    let day_part: Vec<&str> = args[1].split("-").collect();
    if day_part.len() != 2 {
        return Err(usage(args, Some(String::from("Invalid day/part"))));
    }

    let day = day_part[0]
        .parse::<PuzzleDay>()
        .map_err(|e| usage(args, Some(e)))?;
    let part = day_part[1]
        .parse::<PuzzlePart>()
        .map_err(|e| usage(args, Some(e)))?;
    let input_file = args[2].as_str();

    Ok((day, part, input_file))
}

pub fn read_to_lines(input_file_path: &str) -> Result<Lines<BufReader<File>>, String> {
    let Ok(input_file) = File::open(input_file_path) else {
        return Err(format!("Failed to load input file from {input_file_path}"));
    };

    Ok(BufReader::new(input_file).lines())
}
