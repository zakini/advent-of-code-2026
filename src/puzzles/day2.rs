use std::{fs::File, io::Read};

use crate::{puzzle_input::PuzzlePart, solve::Solve};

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
    fn index(&self) -> i64 {
        match self {
            Self::Red => 0,
            Self::Orange => 1,
            Self::Yellow => 2,
            Self::Green => 3,
            Self::Blue => 4,
            Self::Violet => 5,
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
            index_diff + Self::length()
        }
    }
}

impl TryFrom<&char> for Waypoint {
    type Error = String;

    fn try_from(value: &char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err(format!("Cannot convert {value} to Waypoint")),
        }
    }
}

fn read_input(input_file_path: &str) -> Result<Vec<Waypoint>, String> {
    let Ok(mut input_file) = File::open(input_file_path) else {
        return Err(format!("Failed to load input file from {input_file_path}"));
    };

    let mut input = String::new();
    let Ok(_) = input_file.read_to_string(&mut input) else {
        return Err(format!("Failed to load input file from {input_file_path}"));
    };

    input = input.trim().to_string();

    let chars: Vec<char> = input.chars().collect();
    let waypoints_result: Result<Vec<Waypoint>, String> =
        chars.iter().map(Waypoint::try_from).collect();

    Ok(waypoints_result?.to_vec())
}

fn calculate_distance_travelled_for_program(program: &Vec<Waypoint>) -> Result<i64, String> {
    let mut current_waypoint = Waypoint::Red;
    let mut distance_travelled = 0;

    for target_waypoint in program {
        distance_travelled += current_waypoint.distance_to(target_waypoint);
        current_waypoint = *target_waypoint;
    }

    Ok(distance_travelled)
}

pub struct Day2 {}

impl Day2 {
    fn solve_part_1(program: &[Waypoint]) -> Result<i64, String> {
        calculate_distance_travelled_for_program(&program.to_vec())
    }

    fn solve_part_2(program: &[Waypoint]) -> Result<i64, String> {
        let mut optimal_program: Vec<Waypoint> = program.to_vec();
        // This is the optimal order of waypoints to maximise distance travelled
        optimal_program.sort_by_key(|w| match w {
            Waypoint::Red => 0,
            Waypoint::Violet => 1,
            Waypoint::Blue => 2,
            Waypoint::Green => 3,
            Waypoint::Yellow => 4,
            Waypoint::Orange => 5,
        });

        calculate_distance_travelled_for_program(&optimal_program)
    }
}

impl Solve for Day2 {
    fn solve(&self, part: PuzzlePart, input_file_path: &str) -> Result<i64, String> {
        let program = read_input(input_file_path)?;

        match part {
            PuzzlePart::Part1 => Self::solve_part_1(&program),
            PuzzlePart::Part2 => Self::solve_part_2(&program),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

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
    fn it_calculates_an_answer_for_part_1_with_real_input() {
        let input_file_path = "./data/day2/input.txt";
        if !Path::new(input_file_path).exists() {
            return;
        }

        Day2 {}
            .solve(PuzzlePart::Part1, input_file_path)
            .expect("Failed to calculate solution");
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

    #[test]
    fn it_calculates_an_answer_for_part_2_with_real_input() {
        let input_file_path = "./data/day2/input.txt";
        if !Path::new(input_file_path).exists() {
            return;
        }

        Day2 {}
            .solve(PuzzlePart::Part2, input_file_path)
            .expect("Failed to calculate solution");
    }
}
