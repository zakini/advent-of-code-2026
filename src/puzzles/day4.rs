use std::{
    fs::File,
    io::{BufRead, BufReader},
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
struct Barcode {
    elements: Vec<BarcodeColour>,
}

impl Barcode {
    fn len(&self) -> usize {
        self.elements.len()
    }

    fn print(&self, length: usize) -> Barcode {
        let repeats = (length as f64 / self.len() as f64).ceil() as usize;

        Barcode::from(
            self.elements
                .repeat(repeats)
                .iter()
                .take(length)
                .copied()
                .collect::<Vec<BarcodeColour>>(),
        )
    }
}

impl From<Vec<BarcodeColour>> for Barcode {
    fn from(value: Vec<BarcodeColour>) -> Self {
        Self { elements: value }
    }
}

impl IntoIterator for Barcode {
    type Item = BarcodeColour;
    type IntoIter = vec::IntoIter<Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.elements.into_iter()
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

    fn matches(&self, other: &Barcode) -> bool {
        self.len() == other.len()
            && self
                .clone()
                .into_iter()
                .zip(other.clone())
                .all(|(d, c)| match d {
                    Some(d_val) => d_val == c,
                    None => true,
                })
    }

    fn find_all_permutations(&self) -> Vec<Barcode> {
        let mut perms = vec![Barcode::from(vec![])];

        for colour in self.clone().into_iter() {
            match colour {
                Some(c) => {
                    perms = perms
                        .iter()
                        .map(|p| Barcode::from([p.elements.clone(), vec![c]].concat()))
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
                                .map(|p| Barcode::from([p.elements.clone(), vec![*c]].concat()))
                                .collect::<Vec<Barcode>>()
                        })
                        .collect();
                }
            }
        }

        perms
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

fn read_input(input_file_path: &str) -> Result<Vec<DamagedBarcode>, String> {
    let Ok(input_file) = File::open(input_file_path) else {
        return Err(format!("Failed to load input file from {input_file_path}"));
    };

    let mut barcodes = Vec::new();
    for line in BufReader::new(input_file).lines().map_while(Result::ok) {
        barcodes.push(DamagedBarcode::try_from(line.as_str())?);
    }

    Ok(barcodes)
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
                let candidate_damaged_segment: DamagedBarcode = DamagedBarcode::from(
                    damaged_barcode
                        .clone()
                        .into_iter()
                        .take(length)
                        .collect::<Vec<Option<BarcodeColour>>>(),
                );
                let candidate_instruction_lists = candidate_damaged_segment.find_all_permutations();

                found = candidate_instruction_lists
                    .iter()
                    .find(|i| damaged_barcode.matches(&i.print(damaged_barcode.len())))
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
