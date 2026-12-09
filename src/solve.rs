use crate::{puzzle_input, puzzles};

pub trait Solve {
    fn solve(&self, part: puzzle_input::PuzzlePart, input_file_path: &str) -> Result<i64, String>;
}

impl Solve for puzzle_input::PuzzleDay {
    fn solve(&self, part: puzzle_input::PuzzlePart, input_file_path: &str) -> Result<i64, String> {
        let solver = match self {
            puzzle_input::PuzzleDay::Day1 => puzzles::day1::solve,
        };

        solver(part, input_file_path)
    }
}
