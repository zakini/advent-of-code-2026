use std::{
    fs::File,
    io::{BufRead, BufReader},
    ops::Add,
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

#[derive(Clone, Copy)]
struct Vector2d {
    x: i64,
    y: i64,
}

impl Vector2d {
    fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }

    fn perpendicular(&self) -> Self {
        Self::new(self.y, -self.x)
    }
}

impl Add<Vector2d> for Vector2d {
    type Output = Self;

    fn add(self, rhs: Vector2d) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

struct Box2d {
    origin: Vector2d,
    extent: Vector2d,
}

impl Box2d {
    fn new(origin: Vector2d, extent: Vector2d) -> Self {
        Self { origin, extent }
    }

    fn contains(&self, other: Vector2d) -> bool {
        self.origin.x <= other.x
            && other.x <= self.extent.x
            && self.origin.y <= other.y
            && other.y <= self.extent.y
    }
}

type Forest = Vec<Vec<ForestSpace>>;

fn read_input(input_file_path: &str) -> Result<(Forest, Box2d), String> {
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

    let origin = Vector2d::new(0, 0);
    let extent = Vector2d::new(x_bound as i64 - 1, y_bound - 1);
    Ok((forest, Box2d::new(origin, extent)))
}

pub struct Day3 {}

impl Solve for Day3 {
    fn solve(&self, part: PuzzlePart, input_file_path: &str) -> Result<i64, String> {
        let (forest, bounds) = read_input(input_file_path)?;
        let mut box_count = 0;

        for (y, line) in forest.iter().enumerate() {
            for (x, space) in line.iter().enumerate() {
                if *space == ForestSpace::Empty {
                    continue;
                }

                let top_left = Vector2d::new(x as i64, y as i64);

                for (y_offset, next_line) in forest.iter().skip(y).enumerate() {
                    // Only search for axis-aligned boxes in part 1 (i.e. only check y offset 0)
                    if part == PuzzlePart::Part1 && y_offset > 0 {
                        break;
                    }

                    for (x_offset, next_space) in next_line.iter().skip(x + 1).enumerate() {
                        if *next_space == ForestSpace::Empty {
                            continue;
                        }

                        let side_length = Vector2d::new(x_offset as i64 + 1, y_offset as i64);
                        let top_right = top_left + side_length;
                        let bottom_left = top_left + side_length.perpendicular();
                        let bottom_right = top_right + side_length.perpendicular();
                        if !bounds.contains(bottom_left) || !bounds.contains(bottom_right) {
                            continue;
                        }

                        let bottom_left_space =
                            forest[bottom_left.y as usize][bottom_left.x as usize];
                        let bottom_right_space =
                            forest[bottom_right.y as usize][bottom_right.x as usize];
                        if bottom_left_space == ForestSpace::Empty
                            || bottom_right_space == ForestSpace::Empty
                        {
                            continue;
                        }

                        box_count += 1;
                    }
                }
            }
        }

        Ok(box_count as i64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn it_calculates_answer_for_part_1_with_example_1_input_correctly() {
        assert_eq!(
            Day3 {}
                .solve(PuzzlePart::Part1, "./data/day3/part1/example1.txt")
                .expect("Failed to calculate solution"),
            1
        );
    }

    #[test]
    fn it_calculates_answer_for_part_1_with_example_2_input_correctly() {
        assert_eq!(
            Day3 {}
                .solve(PuzzlePart::Part1, "./data/day3/part1/example2.txt")
                .expect("Failed to calculate solution"),
            1
        );
    }

    #[test]
    fn it_calculates_answer_for_part_1_with_example_3_input_correctly() {
        assert_eq!(
            Day3 {}
                .solve(PuzzlePart::Part1, "./data/day3/part1/example3.txt")
                .expect("Failed to calculate solution"),
            1
        );
    }

    #[test]
    fn it_calculates_answer_for_part_1_with_example_4_input_correctly() {
        assert_eq!(
            Day3 {}
                .solve(PuzzlePart::Part1, "./data/day3/part1/example4.txt")
                .expect("Failed to calculate solution"),
            1
        );
    }

    #[test]
    fn it_calculates_answer_for_part_1_with_example_5_input_correctly() {
        assert_eq!(
            Day3 {}
                .solve(PuzzlePart::Part1, "./data/day3/part1/example5.txt")
                .expect("Failed to calculate solution"),
            2
        );
    }

    #[test]
    fn it_calculates_answer_for_part_1_with_example_6_input_correctly() {
        assert_eq!(
            Day3 {}
                .solve(PuzzlePart::Part1, "./data/day3/part1/example6.txt")
                .expect("Failed to calculate solution"),
            2
        );
    }

    #[test]
    fn it_calculates_answer_for_part_1_with_example_7_input_correctly() {
        assert_eq!(
            Day3 {}
                .solve(PuzzlePart::Part1, "./data/day3/part1/example7.txt")
                .expect("Failed to calculate solution"),
            2
        );
    }

    #[test]
    fn it_calculates_answer_for_part_1_with_example_8_input_correctly() {
        assert_eq!(
            Day3 {}
                .solve(PuzzlePart::Part1, "./data/day3/part1/example8.txt")
                .expect("Failed to calculate solution"),
            2
        );
    }

    #[test]
    fn it_calculates_answer_for_part_1_with_example_9_input_correctly() {
        assert_eq!(
            Day3 {}
                .solve(PuzzlePart::Part1, "./data/day3/part1/example9.txt")
                .expect("Failed to calculate solution"),
            5
        );
    }

    #[test]
    fn it_calculates_answer_for_part_1_with_example_10_input_correctly() {
        assert_eq!(
            Day3 {}
                .solve(PuzzlePart::Part1, "./data/day3/part1/example10.txt")
                .expect("Failed to calculate solution"),
            30
        );
    }

    #[test]
    fn it_calculates_an_answer_for_part_1_with_real_input() {
        let input_file_path = "./data/day3/input.txt";
        if !Path::new(input_file_path).exists() {
            return;
        }

        Day3 {}
            .solve(PuzzlePart::Part1, input_file_path)
            .expect("Failed to calculate solution");
    }

    #[test]
    fn it_calculates_answer_for_part_2_with_example_1_input_correctly() {
        assert_eq!(
            Day3 {}
                .solve(PuzzlePart::Part1, "./data/day3/part2/example1.txt")
                .expect("Failed to calculate solution"),
            1
        );
    }

    #[test]
    fn it_calculates_answer_for_part_2_with_example_2_input_correctly() {
        assert_eq!(
            Day3 {}
                .solve(PuzzlePart::Part2, "./data/day3/part2/example2.txt")
                .expect("Failed to calculate solution"),
            1
        );
    }

    #[test]
    fn it_calculates_answer_for_part_2_with_example_3_input_correctly() {
        assert_eq!(
            Day3 {}
                .solve(PuzzlePart::Part2, "./data/day3/part2/example3.txt")
                .expect("Failed to calculate solution"),
            1
        );
    }

    #[test]
    fn it_calculates_answer_for_part_2_with_example_4_input_correctly() {
        assert_eq!(
            Day3 {}
                .solve(PuzzlePart::Part2, "./data/day3/part2/example4.txt")
                .expect("Failed to calculate solution"),
            1
        );
    }

    #[test]
    fn it_calculates_answer_for_part_2_with_example_5_input_correctly() {
        assert_eq!(
            Day3 {}
                .solve(PuzzlePart::Part2, "./data/day3/part2/example5.txt")
                .expect("Failed to calculate solution"),
            6
        );
    }

    #[test]
    fn it_calculates_answer_for_part_2_with_example_6_input_correctly() {
        assert_eq!(
            Day3 {}
                .solve(PuzzlePart::Part2, "./data/day3/part2/example6.txt")
                .expect("Failed to calculate solution"),
            6
        );
    }

    #[test]
    fn it_calculates_answer_for_part_2_with_example_7_input_correctly() {
        assert_eq!(
            Day3 {}
                .solve(PuzzlePart::Part2, "./data/day3/part2/example7.txt")
                .expect("Failed to calculate solution"),
            5
        );
    }

    #[test]
    fn it_calculates_answer_for_part_2_with_example_8_input_correctly() {
        assert_eq!(
            Day3 {}
                .solve(PuzzlePart::Part2, "./data/day3/part2/example8.txt")
                .expect("Failed to calculate solution"),
            196
        );
    }

    #[test]
    fn it_calculates_an_answer_for_part_2_with_real_input() {
        let input_file_path = "./data/day3/input.txt";
        if !Path::new(input_file_path).exists() {
            return;
        }

        Day3 {}
            .solve(PuzzlePart::Part2, input_file_path)
            .expect("Failed to calculate solution");
    }
}
