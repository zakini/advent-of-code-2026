use std::{
    fs::File,
    io::{BufRead, BufReader, Read},
    vec,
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

#[derive(Clone)]
struct DamagedBarcode {
    elements: Vec<Option<BarcodeColour>>,
}

impl DamagedBarcode {
    fn len(&self) -> usize {
        self.elements.len()
    }

    fn valid_instruction_list_for(&self, other: &Self) -> bool {
        let mut candidate_instruction_list = self.clone();
        let other_iter = other.clone().into_iter();
        let chunks = other_iter.as_slice().chunks(self.len()).skip(1);

        for chunk in chunks {
            let chunk_barcode = DamagedBarcode::from(Vec::from(chunk));
            let zipped = candidate_instruction_list
                .clone()
                .into_iter()
                .zip(chunk_barcode);
            for (i, (instruction_element, barcode_element)) in zipped.enumerate() {
                let Some(bar) = barcode_element else {
                    continue;
                };

                match instruction_element {
                    Some(ins) => {
                        if ins != bar {
                            return false;
                        }
                    }
                    None => {
                        candidate_instruction_list.elements[i] = Some(bar);
                    }
                }
            }
        }

        true
    }
}

impl From<Vec<Option<BarcodeColour>>> for DamagedBarcode {
    fn from(value: Vec<Option<BarcodeColour>>) -> Self {
        Self { elements: value }
    }
}

impl TryFrom<&str> for DamagedBarcode {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let mut elements = Vec::new();

        for character in value.chars() {
            let colour = match BarcodeColour::try_from(&character) {
                Ok(c) => Some(c),
                Err(_) if character == '?' => None,
                Err(e) => return Err(e),
            };
            elements.push(colour);
        }

        Ok(Self::from(elements))
    }
}

impl IntoIterator for DamagedBarcode {
    type Item = Option<BarcodeColour>;
    type IntoIter = vec::IntoIter<Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.elements.into_iter()
    }
}

fn read_input_as_lines(input_file_path: &str) -> Result<Vec<DamagedBarcode>, String> {
    let Ok(input_file) = File::open(input_file_path) else {
        return Err(format!("Failed to load input file from {input_file_path}"));
    };

    let mut barcodes = Vec::new();
    for line in BufReader::new(input_file).lines().map_while(Result::ok) {
        barcodes.push(DamagedBarcode::try_from(line.as_str())?);
    }

    Ok(barcodes)
}

fn read_input_as_string(input_file_path: &str) -> Result<Vec<DamagedBarcode>, String> {
    let Ok(mut input_file) = File::open(input_file_path) else {
        return Err(format!("Failed to load input file from {input_file_path}"));
    };

    let mut contents = String::new();
    let Ok(_) = input_file.read_to_string(&mut contents) else {
        return Err(format!("Failed to load input file from {input_file_path}"));
    };

    contents.retain(|c| !c.is_whitespace());

    Ok(vec![DamagedBarcode::try_from(contents.as_str())?])
}

pub struct Day4;

impl Solve for Day4 {
    fn solve(&self, part: PuzzlePart, input_file_path: &str) -> Result<i64, String> {
        let damaged_barcodes = match part {
            PuzzlePart::Part1 => read_input_as_lines(input_file_path)?,
            PuzzlePart::Part2 => read_input_as_string(input_file_path)?,
        };

        let mut total_instruction_count = 0;

        for damaged_barcode in damaged_barcodes {
            let mut found = false;
            for length in 1..damaged_barcode.len() + 1 {
                let candidate_damaged_segment: DamagedBarcode = DamagedBarcode::from(
                    damaged_barcode
                        .clone()
                        .into_iter()
                        .take(length)
                        .collect::<Vec<Option<BarcodeColour>>>(),
                );

                if candidate_damaged_segment.valid_instruction_list_for(&damaged_barcode) {
                    found = true;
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
    use std::path::Path;

    #[test]
    fn it_calculates_answer_for_part_1_with_example_input_correctly() {
        assert_eq!(
            Day4 {}
                .solve(PuzzlePart::Part1, "./data/day4/part1/example.txt")
                .expect("Failed to calculate solution"),
            16
        );
    }

    #[test]
    fn it_calculates_an_answer_for_part_1_with_real_input() {
        let input_file_path = "./data/day4/input.txt";
        if !Path::new(input_file_path).exists() {
            return;
        }

        Day4 {}
            .solve(PuzzlePart::Part1, input_file_path)
            .expect("Failed to calculate solution");
    }

    #[test]
    fn it_calculates_answer_for_part_2_with_example_input_correctly() {
        assert_eq!(
            Day4 {}
                .solve(PuzzlePart::Part2, "./data/day4/part2/example.txt")
                .expect("Failed to calculate solution"),
            16
        );
    }

    #[test]
    fn it_calculates_an_answer_for_part_2_with_real_input() {
        let input_file_path = "./data/day4/input.txt";
        if !Path::new(input_file_path).exists() {
            return;
        }

        Day4 {}
            .solve(PuzzlePart::Part2, input_file_path)
            .expect("Failed to calculate solution");
    }
}
