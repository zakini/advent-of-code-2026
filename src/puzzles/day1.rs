use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader, Lines},
};

use crate::{puzzle_input::PuzzlePart, solve::Solve};

fn read_input(input_file_path: &str) -> Result<Lines<BufReader<File>>, String> {
    let Ok(input_file) = File::open(input_file_path) else {
        return Err(format!("Failed to load input file from {input_file_path}"));
    };

    Ok(BufReader::new(input_file).lines())
}

pub struct Day1 {}

impl Solve for Day1 {
    fn solve(&self, part: PuzzlePart, input_file_path: &str) -> Result<i64, String> {
        let lines = read_input(input_file_path)?;

        let mut id_counts: HashMap<i64, i64> = HashMap::new();

        let mut line_number = 0;
        for line in lines.map_while(Result::ok) {
            line_number += 1;

            let Ok(num) = line.parse::<i64>() else {
                return Err(format!("Failed to parse number on line {line_number}"));
            };

            let count = id_counts.entry(num).or_insert(0);
            *count += 1;
        }

        let mut key_value_pairs: Vec<(i64, i64)> = id_counts.into_iter().collect();
        key_value_pairs.sort_by_key(|(_, a)| *a);

        match part {
            PuzzlePart::Part1 => key_value_pairs.reverse(),
            PuzzlePart::Part2 => (),
        }

        let most_common_keys: Vec<i64> = key_value_pairs.iter().copied().map(|(k, _)| k).collect();
        Ok(most_common_keys.iter().take(3).copied().product::<i64>())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn it_calculates_answer_for_part_1_with_example_input_correctly() {
        assert_eq!(
            Day1 {}
                .solve(PuzzlePart::Part1, "./data/day1/example.txt")
                .expect("Failed to calculate solution"),
            186276
        );
    }

    #[test]
    fn it_calculates_an_answer_for_part_1_with_real_input() {
        let input_file_path = "./data/day1/input.txt";
        if !Path::new(input_file_path).exists() {
            return;
        }

        Day1 {}
            .solve(PuzzlePart::Part1, input_file_path)
            .expect("Failed to calculate solution");
    }

    #[test]
    fn it_calculates_answer_for_part_2_with_example_input_correctly() {
        assert_eq!(
            Day1 {}
                .solve(PuzzlePart::Part2, "./data/day1/example.txt")
                .expect("Failed to calculate solution"),
            193050
        );
    }

    #[test]
    fn it_calculates_an_answer_for_part_2_with_real_input() {
        let input_file_path = "./data/day1/input.txt";
        if !Path::new(input_file_path).exists() {
            return;
        }

        Day1 {}
            .solve(PuzzlePart::Part2, input_file_path)
            .expect("Failed to calculate solution");
    }
}
