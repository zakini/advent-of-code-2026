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

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    fn from(c: &char) -> Result<Self, String> {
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

    fn as_char(&self) -> char {
        match self {
            Waypoint::Red => 'r',
            Waypoint::Orange => 'o',
            Waypoint::Yellow => 'y',
            Waypoint::Green => 'g',
            Waypoint::Blue => 'b',
            Waypoint::Violet => 'v',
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

        let Ok(target_waypoint) = Waypoint::from(&step) else {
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

impl Day2 {
    fn solve_part_1(program: &str) -> Result<i64, String> {
        calculate_distance_travelled_for_program(program)
    }

    fn solve_part_2(program: &str) -> Result<i64, String> {
        let chars: Vec<char> = program.chars().collect();
        let waypoints_result: Result<Vec<Waypoint>, String> =
            chars.iter().map(Waypoint::from).collect();
        let mut waypoints = waypoints_result?.to_vec();
        // This is the optimal order of waypoints to maximise distance travelled
        waypoints.sort_by_key(|w| match w {
            Waypoint::Red => 0,
            Waypoint::Violet => 1,
            Waypoint::Blue => 2,
            Waypoint::Green => 3,
            Waypoint::Yellow => 4,
            Waypoint::Orange => 5,
        });
        let optimal_program: String = waypoints.iter().map(|w| w.as_char()).collect();

        calculate_distance_travelled_for_program(optimal_program.as_str())
    }
}

impl Solve for Day2 {
    fn solve(&self, part: PuzzlePart, input_file_path: &str) -> Result<i64, String> {
        let program = read_input(input_file_path)?;

        match part {
            PuzzlePart::Part1 => Self::solve_part_1(program.as_str()),
            PuzzlePart::Part2 => Self::solve_part_2(program.as_str()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_calculates_answer_for_part_1_with_example_1_input_correctly() {
        assert_eq!(
            Day2 {}
                .solve(PuzzlePart::Part1, "./data/day2/part1/example1.txt")
                .expect("Failed to calculate solution"),
            16
        );
    }

    #[test]
    fn it_calculates_answer_for_part_1_with_example_2_input_correctly() {
        assert_eq!(
            Day2 {}
                .solve(PuzzlePart::Part1, "./data/day2/part1/example2.txt")
                .expect("Failed to calculate solution"),
            11
        );
    }

    #[test]
    fn it_calculates_answer_for_part_1_with_example_3_input_correctly() {
        assert_eq!(
            Day2 {}
                .solve(PuzzlePart::Part1, "./data/day2/part1/example3.txt")
                .expect("Failed to calculate solution"),
            30
        );
    }

    #[test]
    fn it_calculates_answer_for_part_1_with_example_4_input_correctly() {
        assert_eq!(
            Day2 {}
                .solve(PuzzlePart::Part1, "./data/day2/part1/example4.txt")
                .expect("Failed to calculate solution"),
            35
        );
    }

    #[test]
    fn it_calculates_answer_for_part_2_with_example_1_input_correctly() {
        assert_eq!(
            Day2 {}
                .solve(PuzzlePart::Part2, "./data/day2/part2/example1.txt")
                .expect("Failed to calculate solution"),
            32
        );
    }

    #[test]
    fn it_calculates_answer_for_part_2_with_example_2_input_correctly() {
        assert_eq!(
            Day2 {}
                .solve(PuzzlePart::Part2, "./data/day2/part2/example2.txt")
                .expect("Failed to calculate solution"),
            33
        );
    }

    #[test]
    fn it_calculates_answer_for_part_2_with_example_3_input_correctly() {
        assert_eq!(
            Day2 {}
                .solve(PuzzlePart::Part2, "./data/day2/part2/example3.txt")
                .expect("Failed to calculate solution"),
            55
        );
    }

    #[test]
    fn it_calculates_answer_for_part_2_with_example_4_input_correctly() {
        assert_eq!(
            Day2 {}
                .solve(PuzzlePart::Part2, "./data/day2/part2/example4.txt")
                .expect("Failed to calculate solution"),
            103
        );
    }
}
