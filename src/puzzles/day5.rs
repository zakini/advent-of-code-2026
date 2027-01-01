use std::{collections::HashSet, fmt::Display, fs, str::FromStr};

use regex::regex;

use crate::{puzzle_input::PuzzlePart, solve::Solve};

#[derive(Clone, Copy)]
enum MicrowaveButton {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Octal,
    Backspace,
}

impl MicrowaveButton {
    fn press(&self, state: Option<i64>) -> i64 {
        let current_state = state.unwrap_or(0);

        match self {
            Self::Append(v) => {
                let mut s = current_state.to_string();
                match v.to_string().chars().next() {
                    Some(char) => {
                        s.push(char);

                        s.parse().map_err(|_| "Failed")
                    }
                    None => Err("Failed"),
                }
            }
            Self::Multiply(v) => Ok(current_state * (*v as i64)),
            Self::Divide(v) => Ok((current_state as f64 / *v as f64).floor() as i64),
            Self::Replace(a, b) => {
                let s = current_state.to_string();
                s.replace(&a.to_string(), &b.to_string())
                    .parse()
                    .map_err(|_| "Failed")
            }
            Self::Octal => format!("{current_state:o}").parse().map_err(|_| "Failed"),
            Self::Backspace => {
                let mut s = current_state.to_string();
                s.pop();

                if s.is_empty() {
                    Ok(0)
                } else {
                    s.parse().map_err(|_| "Failed")
                }
            }
        }
        .unwrap_or_else(|_| panic!("Failed to apply {self} to {current_state}"))
    }
}

impl FromStr for MicrowaveButton {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // See: https://regex101.com/r/lyGaC1/1/unit-tests
        let re = regex!(
            r"\[(?:(?<symbol>[*/])?(?<v>\d)|(?<r1>\d)->(?<r2>\d)|(?<oct>oct)|(?<bksp>bksp))\]"
        );
        let Some(captures) = re.captures(s) else {
            return Err(format!("Failed to parse {s} into a microwave button"));
        };

        if captures.name("oct").is_some() {
            return Ok(MicrowaveButton::Octal);
        }

        if captures.name("bksp").is_some() {
            return Ok(MicrowaveButton::Backspace);
        }

        if let Some(v) = captures.name("v") {
            let value = v
                .as_str()
                .parse()
                .unwrap_or_else(|_| panic!("Failed to parse value of {s}"));

            if value > 9 {
                return Err(format!("Value in {s} is more than one digit"));
            }

            return match captures.name("symbol") {
                Some(symbol) => match symbol.as_str() {
                    "*" => Ok(MicrowaveButton::Multiply(value)),
                    "/" => Ok(MicrowaveButton::Divide(value)),
                    _ => panic!("Failed to parse symbol of {s}"),
                },
                None => Ok(MicrowaveButton::Append(value)),
            };
        }

        if let Some(r1) = captures.name("r1")
            && let Some(r2) = captures.name("r2")
        {
            return Ok(MicrowaveButton::Replace(
                r1.as_str()
                    .parse()
                    .unwrap_or_else(|_| panic!("Failed to parse value of {s}")),
                r2.as_str()
                    .parse()
                    .unwrap_or_else(|_| panic!("Failed to parse value of {s}")),
            ));
        }

        panic!("Failed to parse {s} into a microwave button");
    }
}

impl Display for MicrowaveButton {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Append(v) => write!(f, "[{v}]"),
            Self::Multiply(v) => write!(f, "[*{v}]"),
            Self::Divide(v) => write!(f, "[/{v}]"),
            Self::Replace(a, b) => write!(f, "[{a}->{b}]"),
            Self::Octal => write!(f, "[oct]"),
            Self::Backspace => write!(f, "[bksp]"),
        }
    }
}

fn read_input(input_file_path: &str) -> Result<Vec<MicrowaveButton>, String> {
    let Ok(input) = fs::read_to_string(input_file_path) else {
        return Err(format!("Failed to load input file from {input_file_path}"));
    };

    input.trim().split(" ").map(|s| s.parse()).collect()
}

fn find_sets(buttons: &Vec<MicrowaveButton>, length: usize) -> Vec<Vec<MicrowaveButton>> {
    if length == 0 {
        return Vec::new();
    }

    let mut sets = Vec::new();
    for button in buttons {
        if length == 1 {
            sets.push(Vec::from([*button]));
        }

        for tail in find_sets(buttons, length - 1) {
            sets.push([&[*button], tail.as_slice()].concat());
        }
    }

    sets
}

// The types get more complicated if this lint rule is obeyed here
#[allow(clippy::ptr_arg)]
fn permute(buttons: &Vec<MicrowaveButton>) -> Vec<Vec<MicrowaveButton>> {
    if buttons.is_empty() {
        return Vec::new();
    }

    if buttons.len() == 1 {
        return Vec::from([buttons.clone()]);
    }

    let mut permutations = Vec::new();
    for (i, button) in buttons.iter().enumerate() {
        let other_buttons = buttons
            .iter()
            .enumerate()
            .filter(|(j, _)| i != *j)
            .map(|(_, b)| b)
            .copied()
            .collect();
        for tail in permute(&other_buttons) {
            permutations.push([&[*button], tail.as_slice()].concat());
        }
    }

    permutations
}

fn mash_buttons(
    buttons: &Vec<MicrowaveButton>,
    frontier_times: &HashSet<i64>,
) -> Option<HashSet<i64>> {
    let mut new_frontier_times = HashSet::new();

    if frontier_times.is_empty() {
        for button in buttons {
            new_frontier_times.insert(button.press(None));
        }

        return Some(new_frontier_times);
    }

    for time in frontier_times {
        if *time > 9999 {
            continue;
        }

        for button in buttons {
            let new_time = button.press(Some(*time));
            if new_time > 9999 {
                continue;
            }
            new_frontier_times.insert(new_time);
        }
    }

    if new_frontier_times.is_empty() {
        None
    } else {
        Some(new_frontier_times)
    }
}

pub struct Day5;

impl Day5 {
    fn solve_part_1(buttons: Vec<MicrowaveButton>) -> Result<String, String> {
        let button_sets: Vec<Vec<MicrowaveButton>> =
            (1..=3).flat_map(|i| find_sets(&buttons, i)).collect();
        let button_sequences: Vec<Vec<MicrowaveButton>> =
            button_sets.iter().flat_map(permute).collect();

        let all_times: Vec<i64> = button_sequences
            .iter()
            .map(|s| s.iter().fold(0, |acc, b| b.press(Some(acc))))
            .collect();

        let unique_times: HashSet<i64> = HashSet::from_iter(all_times.iter().copied());

        Ok(unique_times.iter().sum::<i64>().to_string())
    }

    fn solve_part_2(buttons: Vec<MicrowaveButton>) -> Result<String, String> {
        let mut times = HashSet::new();
        let mut frontier_times = HashSet::from([0]);

        while !frontier_times.is_empty() {
            let Some(new_times) = mash_buttons(&buttons, &frontier_times) else {
                break;
            };
            frontier_times = new_times.difference(&times).copied().collect();
            times.extend(new_times);
        }

        Ok(times.iter().sum::<i64>().to_string())
    }
}

impl Solve for Day5 {
    fn solve(&self, part: PuzzlePart, input_file_path: &str) -> Result<String, String> {
        let buttons = read_input(input_file_path)?;

        match part {
            PuzzlePart::Part1 => Self::solve_part_1(buttons),
            PuzzlePart::Part2 => Self::solve_part_2(buttons),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn it_calculates_answer_for_part_1_with_example_input_correctly() {
        assert_eq!(
            Day5 {}
                .solve(PuzzlePart::Part1, "./data/day5/example.txt")
                .expect("Failed to calculate solution"),
            "4268"
        );
    }

    #[test]
    fn it_calculates_an_answer_for_part_1_with_real_input() {
        let input_file_path = "./data/day5/input.txt";
        if !Path::new(input_file_path).exists() {
            return;
        }

        Day5 {}
            .solve(PuzzlePart::Part1, input_file_path)
            .expect("Failed to calculate solution");
    }

    #[test]
    fn it_calculates_answer_for_part_2_with_example_input_correctly() {
        assert_eq!(
            Day5 {}
                .solve(PuzzlePart::Part2, "./data/day5/example.txt")
                .expect("Failed to calculate solution"),
            "35332647"
        );
    }

    #[test]
    fn it_calculates_an_answer_for_part_2_with_real_input() {
        let input_file_path = "./data/day5/input.txt";
        if !Path::new(input_file_path).exists() {
            return;
        }

        Day5 {}
            .solve(PuzzlePart::Part2, input_file_path)
            .expect("Failed to calculate solution");
    }
}
