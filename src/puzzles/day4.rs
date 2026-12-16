use std::{
    fs::File,
    io::{BufRead, BufReader},
};

use crate::{puzzle_input::PuzzlePart, solve::Solve};

#[derive(Clone, Copy, PartialEq, Eq)]
enum BarcodeColour {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<&char> for BarcodeColour {
    type Error = String;

    fn try_from(value: &char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err(format!("Cannot convert {value} to BarcodeColour")),
        }
    }
}

type Barcode = Vec<BarcodeColour>;
type DamagedBarcode = Vec<Option<BarcodeColour>>;

fn parse_barcode(s: &str) -> Result<DamagedBarcode, String> {
    let mut barcode = Vec::new();

    for character in s.chars() {
        let colour = match BarcodeColour::try_from(&character) {
            Ok(c) => Some(c),
            Err(_) if character == '?' => None,
            Err(e) => return Err(e),
        };
        barcode.push(colour);
    }

    Ok(barcode)
}

fn barcode_matches_damaged(damaged: &DamagedBarcode, complete: &Barcode) -> bool {
    damaged.len() == complete.len()
        && damaged.iter().zip(complete.iter()).all(|(d, c)| match d {
            Some(d_val) => d_val == c,
            None => true,
        })
}

fn print_barcode(instruction_list: &Barcode, length: usize) -> Barcode {
    let repeats = (length as f64 / instruction_list.len() as f64).ceil() as usize;

    instruction_list
        .repeat(repeats)
        .iter()
        .take(length)
        .copied()
        .collect()
}

fn read_input(input_file_path: &str) -> Result<Vec<DamagedBarcode>, String> {
    let Ok(input_file) = File::open(input_file_path) else {
        return Err(format!("Failed to load input file from {input_file_path}"));
    };

    let mut barcodes = Vec::new();
    for line in BufReader::new(input_file).lines().map_while(Result::ok) {
        barcodes.push(parse_barcode(&line)?);
    }

    Ok(barcodes)
}

fn find_all_barcode_permutations(damaged: DamagedBarcode) -> Vec<Barcode> {
    let mut perms: Vec<Barcode> = vec![vec![]];

    for colour in damaged {
        match colour {
            Some(c) => {
                perms = perms
                    .iter()
                    .map(|p| [p.clone(), vec![c]].concat())
                    .collect()
            }
            None => {
                let all_colours = [
                    BarcodeColour::Red,
                    BarcodeColour::Orange,
                    BarcodeColour::Yellow,
                    BarcodeColour::Green,
                    BarcodeColour::Blue,
                    BarcodeColour::Violet,
                ];
                perms = all_colours
                    .iter()
                    .flat_map(|c| {
                        perms
                            .iter()
                            .map(|p| [p.clone(), vec![*c]].concat())
                            .collect::<Vec<Barcode>>()
                    })
                    .collect();
            }
        }
    }

    perms
}

pub struct Day4;

impl Solve for Day4 {
    fn solve(&self, part: PuzzlePart, input_file_path: &str) -> Result<i64, String> {
        match part {
            PuzzlePart::Part1 => (),
            PuzzlePart::Part2 => todo!(),
        }

        let damaged_barcodes = read_input(input_file_path)?;
        let mut total_instruction_count = 0;

        for damaged_barcode in damaged_barcodes {
            let mut found = false;
            for length in 1..damaged_barcode.len() + 1 {
                let candidate_damaged_segment: DamagedBarcode =
                    damaged_barcode.iter().take(length).copied().collect();
                let candidate_instruction_lists =
                    find_all_barcode_permutations(candidate_damaged_segment);

                found = candidate_instruction_lists
                    .iter()
                    .find(|i| {
                        barcode_matches_damaged(
                            &damaged_barcode,
                            &print_barcode(i, damaged_barcode.len()),
                        )
                    })
                    .is_some();

                if found {
                    total_instruction_count += length as i64;
                    break;
                }
            }

            if !found {
                return Err("Failed to find valid instruction set for barcode".to_owned());
            }
        }

        Ok(total_instruction_count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_calculates_answer_for_part_1_with_example_input_correctly() {
        assert_eq!(
            Day4 {}
                .solve(PuzzlePart::Part1, "./data/day4/example.txt")
                .expect("Failed to calculate solution"),
            16
        );
    }

    #[test]
    fn it_calculates_an_answer_for_part_1_with_real_input() {
        Day4 {}
            .solve(PuzzlePart::Part1, "./data/day4/input.txt")
            .expect("Failed to calculate solution");
    }
}
