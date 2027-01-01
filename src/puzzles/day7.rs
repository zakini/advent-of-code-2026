use std::str::FromStr;

use regex::regex;
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use crate::{
    puzzle_input::{PuzzlePart, read_to_lines},
    solve::Solve,
    vector2d::Vector2d,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum ResolvedPosition {
    Absolute(Vector2d),
}

#[derive(Debug, Clone)]
enum Position {
    Absolute(ResolvedPosition),
    Relative(String, Vector2d),
    Between(String, String),
}

impl FromStr for Position {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // See: https://regex101.com/r/Q1B69c/2/unit-tests
        let re = regex!(
            r"^[A-Z]+ is (?:at (?<abs_x>\d+),(?<abs_y>\d+)|(?<rel_x>[+-]\d+),(?<rel_y>[+-]\d+) from (?<rel_t>[A-Z]+)|between (?<btwn_a>[A-Z]+) and (?<btwn_b>[A-Z]+))"
        );
        let Some(captures) = re.captures(s) else {
            return Err(format!("Failed to parse {s} into a position"));
        };

        let parse_coord = |name: &str| -> Result<i64, ()> {
            captures
                .name(name)
                .ok_or(())?
                .as_str()
                .parse()
                .map_err(|_| ())
        };
        let parse_id = |name: &str| -> Result<String, ()> {
            Ok(captures.name(name).ok_or(())?.as_str().to_owned())
        };

        if captures.name("abs_x").is_some() {
            let x = parse_coord("abs_x")
                .unwrap_or_else(|_| panic!("Failed to parse {s} into a position"));
            let y = parse_coord("abs_y")
                .unwrap_or_else(|_| panic!("Failed to parse {s} into a position"));
            return Ok(Self::Absolute(ResolvedPosition::Absolute(Vector2d::new(
                x, y,
            ))));
        }

        if captures.name("rel_x").is_some() {
            let x = parse_coord("rel_x")
                .unwrap_or_else(|_| panic!("Failed to parse {s} into a position"));
            let y = parse_coord("rel_y")
                .unwrap_or_else(|_| panic!("Failed to parse {s} into a position"));
            let target =
                parse_id("rel_t").unwrap_or_else(|_| panic!("Failed to parse {s} into a position"));
            return Ok(Self::Relative(target, Vector2d::new(x, y)));
        }

        if captures.name("btwn_a").is_some() {
            let a = parse_id("btwn_a")
                .unwrap_or_else(|_| panic!("Failed to parse {s} into a position"));
            let b = parse_id("btwn_b")
                .unwrap_or_else(|_| panic!("Failed to parse {s} into a position"));
            return Ok(Self::Between(a, b));
        }

        panic!("Failed to parse {s} into a position")
    }
}

fn read_input(input_file_path: &str) -> Result<HashMap<String, Vec<Position>>, String> {
    let re = regex!(r"^([A-Z]+)");

    let mut positions = HashMap::default();
    for line in read_to_lines(input_file_path)?.map_while(Result::ok) {
        let Some(captures) = re.captures(&line) else {
            return Err(format!("Failed to parse {line} into an position"));
        };

        positions
            .entry(captures[1].to_owned())
            .or_insert(Vec::new())
            .push(
                line.parse()
                    .unwrap_or_else(|_| panic!("Failed to parse {line} into an position")),
            );
    }

    Ok(positions)
}

fn resolve_position(
    positions: &mut HashMap<String, Vec<Position>>,
    target: &str,
) -> ResolvedPosition {
    let target_positions = positions
        .get(target)
        .unwrap_or_else(|| panic!("Failed to find location ID {target}"))
        .clone();
    let resolutions: HashSet<ResolvedPosition> = target_positions
        .iter()
        .map(|position| match position.clone() {
            Position::Absolute(p) => p,
            Position::Relative(l, v) => {
                let ResolvedPosition::Absolute(l_position) = resolve_position(positions, &l);
                ResolvedPosition::Absolute(l_position + v)
            }
            Position::Between(a, b) => {
                let ResolvedPosition::Absolute(a_position) = resolve_position(positions, &a);
                let ResolvedPosition::Absolute(b_position) = resolve_position(positions, &b);

                ResolvedPosition::Absolute(b_position + ((a_position - b_position) / 2))
            }
        })
        .collect();

    if resolutions.len() != 1 {
        panic!("Failed to resolve {target}");
    }

    let resolved = resolutions.iter().next().unwrap();

    positions.insert(target.to_owned(), vec![Position::Absolute(*resolved)]);

    *resolved
}

pub struct Day7;

impl Solve for Day7 {
    fn solve(&self, part: PuzzlePart, input_file_path: &str) -> Result<String, String> {
        match part {
            PuzzlePart::Part1 => (),
            PuzzlePart::Part2 => todo!(),
        }

        let mut positions = read_input(input_file_path)?;

        let ResolvedPosition::Absolute(shovel_position) =
            resolve_position(&mut positions, "SHOVEL");

        Ok(shovel_position.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn it_calculates_answer_for_part_1_with_example_input_correctly() {
        assert_eq!(
            Day7 {}
                .solve(PuzzlePart::Part1, "./data/day7/example.txt")
                .expect("Failed to calculate solution"),
            "10185,13797"
        );
    }

    #[test]
    fn it_calculates_an_answer_for_part_1_with_real_input() {
        let input_file_path = "./data/day7/input.txt";
        if !Path::new(input_file_path).exists() {
            return;
        }

        Day7 {}
            .solve(PuzzlePart::Part1, input_file_path)
            .expect("Failed to calculate solution");
    }
}
