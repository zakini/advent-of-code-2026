use std::{fs::File, io::Read};

use crate::{puzzle_input::PuzzlePart, solve::Solve};

fn read_input(input_file_path: &str) -> Result<String, String> {
    let Ok(mut input_file) = File::open(input_file_path) else {
        return Err(format!("Failed to load input file from {input_file_path}"));
    };

    let mut input = String::new();
    let Ok(_) = input_file.read_to_string(&mut input) else {
        return Err(format!("Failed to load input file from {input_file_path}"));
    };
    Ok(input.trim().to_string())
}

enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    fn from(c: char) -> Result<Self, String> {
        match c {
            'r' => Ok(Waypoint::Red),
            'o' => Ok(Waypoint::Orange),
            'y' => Ok(Waypoint::Yellow),
            'g' => Ok(Waypoint::Green),
            'b' => Ok(Waypoint::Blue),
            'v' => Ok(Waypoint::Violet),
            _ => Err(format!("Cannot convert {c} to Waypoint")),
        }
    }

    fn index(&self) -> i64 {
        match self {
            Waypoint::Red => 0,
            Waypoint::Orange => 1,
            Waypoint::Yellow => 2,
            Waypoint::Green => 3,
            Waypoint::Blue => 4,
            Waypoint::Violet => 5,
        }
    }

    fn length() -> i64 {
        6
    }

    fn distance_to(&self, other: &Self) -> i64 {
        let index_diff = other.index() - self.index();

        if index_diff > 0 {
            index_diff
        } else {
            index_diff + Waypoint::length()
        }
    }
}

fn calculate_distance_travelled_for_program(program: &str) -> Result<i64, String> {
    let mut current_waypoint = Waypoint::Red;
    let mut distance_travelled = 0;

    let mut program_index = -1;

    for step in program.chars() {
        program_index += 1;

        let Ok(target_waypoint) = Waypoint::from(step) else {
            return Err(format!(
                "Failed to parse {step} at index {program_index} in program"
            ));
        };

        distance_travelled += current_waypoint.distance_to(&target_waypoint);
        current_waypoint = target_waypoint;
    }

    Ok(distance_travelled)
}

pub struct Day2 {}

impl Solve for Day2 {
    fn solve(&self, part: PuzzlePart, input_file_path: &str) -> Result<i64, String> {
        match part {
            PuzzlePart::Part1 => (),
            PuzzlePart::Part2 => todo!(),
        }

        let program = read_input(input_file_path)?;

        calculate_distance_travelled_for_program(&program)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_calculates_answer_for_part_1_with_example_1_input_correctly() {
        assert_eq!(
            Day2 {}
                .solve(PuzzlePart::Part1, "./data/day2/example1.txt")
                .expect("Failed to calculate solution"),
            16
        );
    }

    #[test]
    fn it_calculates_answer_for_part_1_with_example_2_input_correctly() {
        assert_eq!(
            Day2 {}
                .solve(PuzzlePart::Part1, "./data/day2/example2.txt")
                .expect("Failed to calculate solution"),
            11
        );
    }

    #[test]
    fn it_calculates_answer_for_part_1_with_example_3_input_correctly() {
        assert_eq!(
            Day2 {}
                .solve(PuzzlePart::Part1, "./data/day2/example3.txt")
                .expect("Failed to calculate solution"),
            30
        );
    }

    #[test]
    fn it_calculates_answer_for_part_1_with_example_4_input_correctly() {
        assert_eq!(
            Day2 {}
                .solve(PuzzlePart::Part1, "./data/day2/example4.txt")
                .expect("Failed to calculate solution"),
            35
        );
    }
}
