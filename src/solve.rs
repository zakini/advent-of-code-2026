use crate::{puzzle_input, puzzles};

pub trait Solve {
    fn solve(
        &self,
        part: puzzle_input::PuzzlePart,
        input_file_path: &str,
    ) -> Result<String, String>;
}

impl Solve for puzzle_input::PuzzleDay {
    fn solve(
        &self,
        part: puzzle_input::PuzzlePart,
        input_file_path: &str,
    ) -> Result<String, String> {
        let day: Box<dyn Solve> = match self {
            puzzle_input::PuzzleDay::Day1 => Box::new(puzzles::day1::Day1 {}),
            puzzle_input::PuzzleDay::Day2 => Box::new(puzzles::day2::Day2 {}),
            puzzle_input::PuzzleDay::Day3 => Box::new(puzzles::day3::Day3 {}),
            puzzle_input::PuzzleDay::Day4 => Box::new(puzzles::day4::Day4 {}),
            puzzle_input::PuzzleDay::Day5 => Box::new(puzzles::day5::Day5 {}),
            puzzle_input::PuzzleDay::Day6 => Box::new(puzzles::day6::Day6 {}),
            puzzle_input::PuzzleDay::Day7 => Box::new(puzzles::day7::Day7 {}),
        };

        day.solve(part, input_file_path)
    }
}
