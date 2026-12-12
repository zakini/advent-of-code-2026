use std::{
    fs::File,
    io::{BufRead, BufReader},
};

use crate::{puzzle_input::PuzzlePart, solve::Solve};

#[derive(Clone, Copy, PartialEq, Eq)]
enum ForestSpace {
    Tree,
    Empty,
}

impl TryFrom<&char> for ForestSpace {
    type Error = String;

    fn try_from(value: &char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Self::Tree),
            '.' => Ok(Self::Empty),
            _ => Err(format!("Cannot convert {value} to ForestSpace")),
        }
    }
}

type Forest = Vec<Vec<ForestSpace>>;
type Bounds = (usize, usize);

fn read_input(input_file_path: &str) -> Result<(Forest, Bounds), String> {
    let Ok(input_file) = File::open(input_file_path) else {
        return Err(format!("Failed to load input file from {input_file_path}"));
    };

    let mut forest = Vec::new();
    let mut x_bound = 0;
    let mut y_bound = 0;
    for line in BufReader::new(input_file).lines().map_while(Result::ok) {
        y_bound += 1;

        let mut vec_results = Vec::new();
        for character in line.chars() {
            vec_results.push(ForestSpace::try_from(&character));
        }
        let result_vec: Result<Vec<ForestSpace>, String> = vec_results.iter().cloned().collect();
        let forest_line = result_vec?.to_vec();

        if x_bound == 0 {
            x_bound = forest_line.len();
        } else if x_bound != forest_line.len() {
            return Err("All lines must have the same length".to_owned());
        }

        forest.push(forest_line);
    }

    Ok((forest, (x_bound, y_bound)))
}

pub struct Day3 {}

impl Solve for Day3 {
    fn solve(&self, part: PuzzlePart, input_file_path: &str) -> Result<i64, String> {
        match part {
            PuzzlePart::Part1 => (),
            PuzzlePart::Part2 => todo!(),
        }

        let (forest, (_x_bound, y_bound)) = read_input(input_file_path)?;
        let mut box_count = 0;

        for (y, line) in forest.iter().enumerate() {
            for (x, space) in line.iter().enumerate() {
                if *space == ForestSpace::Empty {
                    continue;
                }

                for (next_x, next_space) in line.iter().skip(x + 1).enumerate() {
                    if *next_space == ForestSpace::Empty {
                        continue;
                    }

                    let side_length = next_x + 1;
                    if y + side_length >= y_bound {
                        continue;
                    }

                    let bottom_left = forest[y + side_length][x];
                    let bottom_right = forest[y + side_length][x + side_length];
                    if bottom_left == ForestSpace::Empty || bottom_right == ForestSpace::Empty {
                        continue;
                    }

                    box_count += 1;
                }
            }
        }

        Ok(box_count as i64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_calculates_answer_for_part_1_with_example_1_input_correctly() {
        assert_eq!(
            Day3 {}
                .solve(PuzzlePart::Part1, "./data/day3/example1.txt")
                .expect("Failed to calculate solution"),
            1
        );
    }

    #[test]
    fn it_calculates_answer_for_part_1_with_example_2_input_correctly() {
        assert_eq!(
            Day3 {}
                .solve(PuzzlePart::Part1, "./data/day3/example2.txt")
                .expect("Failed to calculate solution"),
            1
        );
    }

    #[test]
    fn it_calculates_answer_for_part_1_with_example_3_input_correctly() {
        assert_eq!(
            Day3 {}
                .solve(PuzzlePart::Part1, "./data/day3/example3.txt")
                .expect("Failed to calculate solution"),
            1
        );
    }

    #[test]
    fn it_calculates_answer_for_part_1_with_example_4_input_correctly() {
        assert_eq!(
            Day3 {}
                .solve(PuzzlePart::Part1, "./data/day3/example4.txt")
                .expect("Failed to calculate solution"),
            1
        );
    }

    #[test]
    fn it_calculates_answer_for_part_1_with_example_5_input_correctly() {
        assert_eq!(
            Day3 {}
                .solve(PuzzlePart::Part1, "./data/day3/example5.txt")
                .expect("Failed to calculate solution"),
            2
        );
    }

    #[test]
    fn it_calculates_answer_for_part_1_with_example_6_input_correctly() {
        assert_eq!(
            Day3 {}
                .solve(PuzzlePart::Part1, "./data/day3/example6.txt")
                .expect("Failed to calculate solution"),
            2
        );
    }

    #[test]
    fn it_calculates_answer_for_part_1_with_example_7_input_correctly() {
        assert_eq!(
            Day3 {}
                .solve(PuzzlePart::Part1, "./data/day3/example7.txt")
                .expect("Failed to calculate solution"),
            2
        );
    }

    #[test]
    fn it_calculates_answer_for_part_1_with_example_8_input_correctly() {
        assert_eq!(
            Day3 {}
                .solve(PuzzlePart::Part1, "./data/day3/example8.txt")
                .expect("Failed to calculate solution"),
            2
        );
    }

    #[test]
    fn it_calculates_answer_for_part_1_with_example_9_input_correctly() {
        assert_eq!(
            Day3 {}
                .solve(PuzzlePart::Part1, "./data/day3/example9.txt")
                .expect("Failed to calculate solution"),
            5
        );
    }

    #[test]
    fn it_calculates_answer_for_part_1_with_example_10_input_correctly() {
        assert_eq!(
            Day3 {}
                .solve(PuzzlePart::Part1, "./data/day3/example10.txt")
                .expect("Failed to calculate solution"),
            30
        );
    }
}
