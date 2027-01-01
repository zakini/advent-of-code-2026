use crate::{
    puzzle_input::{PuzzlePart, read_to_lines},
    solve::Solve,
};
use regex::regex;
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};
use std::str::FromStr;

struct Light {
    id: i64,
    neighbours: HashSet<i64>,
}

impl Light {
    fn new(id: i64, neighbours: Option<HashSet<i64>>) -> Self {
        Self {
            id,
            neighbours: neighbours.unwrap_or_default(),
        }
    }
}

impl FromStr for Light {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // See: https://regex101.com/r/vYEk1N/1/unit-tests
        let re = regex!(r"(?<from>\d+)-(?<to>\d+(?:,\d+)*)");
        let Some(captures) = re.captures(s) else {
            return Err(format!("Failed to parse {s} into a light"));
        };

        let id = match captures.name("from") {
            Some(f) => f
                .as_str()
                .parse()
                .unwrap_or_else(|_| panic!("Failed to parse {s} into a light")),
            None => return Err(format!("Failed to parse {s} into a light")),
        };

        let neighbours = match captures.name("to") {
            Some(t) => {
                let lights = t
                    .as_str()
                    .split(",")
                    .map(|s| {
                        s.parse()
                            .unwrap_or_else(|_| panic!("Failed to parse {s} into a light"))
                    })
                    .collect::<Vec<i64>>();

                HashSet::from_iter(lights.iter().copied())
            }
            None => return Err(format!("Failed to parse {s} into a light")),
        };

        Ok(Self::new(id, Some(neighbours)))
    }
}

fn read_input(input_file_path: &str) -> Result<Vec<Light>, String> {
    read_to_lines(input_file_path)?
        .map_while(Result::ok)
        .map(|l| l.parse())
        .collect()
}

fn build_light_graph(lights: Vec<Light>) -> HashMap<i64, HashSet<i64>> {
    lights.iter().fold(HashMap::default(), |mut acc, l| {
        acc.entry(l.id)
            .and_modify(|l_neighbours| {
                l_neighbours.extend(l.neighbours.clone());
            })
            .or_insert(l.neighbours.clone());

        for n_id in l.neighbours.clone() {
            acc.entry(n_id)
                .and_modify(|n_neighbours| {
                    n_neighbours.insert(l.id);
                })
                .or_insert(HashSet::from_iter([l.id]));
        }

        acc
    })
}

pub struct Day6;

impl Solve for Day6 {
    fn solve(&self, part: PuzzlePart, input_file_path: &str) -> Result<String, String> {
        match part {
            PuzzlePart::Part1 => (),
            PuzzlePart::Part2 => todo!(),
        };

        let lights = read_input(input_file_path)?;
        let light_graph = build_light_graph(lights);

        let mut light_eccentricities: HashMap<i64, i64> = HashMap::default();
        // HACK Rust's formatters for CodeLLDB break when an iterator is created for a
        // HashMap/HashSet that contains a nested HashSet/HashMap. Iterating over a copy of the keys
        // of this HashMap gets around that
        for id in light_graph.keys().copied().collect::<Vec<i64>>() {
            let neighbours = light_graph
                .get(&id)
                .unwrap_or_else(|| panic!("Failed to find light ID {id}"));
            let mut light_distances: HashMap<i64, i64> = HashMap::default();
            light_distances.insert(id, 0_i64);
            let mut frontier_lights: HashSet<i64> = neighbours.clone();

            while !frontier_lights.is_empty() {
                let mut next_frontier = HashSet::default();

                for next_id in frontier_lights {
                    let next_neighbours = light_graph
                        .get(&next_id)
                        .unwrap_or_else(|| panic!("Failed to find light ID {next_id}"));
                    let shortest_distance_here = next_neighbours
                        .iter()
                        .flat_map(|n_id| light_distances.get(n_id))
                        .min()
                        .unwrap_or_else(|| panic!("Light ID {next_id} has no neighbours"));
                    light_distances.insert(next_id, *shortest_distance_here + 1);

                    next_frontier.extend(
                        next_neighbours
                            .iter()
                            .filter(|n| !light_distances.contains_key(n)),
                    );
                }

                frontier_lights = next_frontier;
            }

            let eccentricity = light_distances
                .values()
                .max()
                .unwrap_or_else(|| panic!("Failed to find any distances from {}", id));
            light_eccentricities.insert(id, *eccentricity);
        }

        Ok(light_eccentricities
            .iter()
            .min_by(|(_, a_d), (_, b_d)| a_d.cmp(b_d))
            .map(|(id, _)| id)
            .expect("Failed to calculate any eccentricities")
            .to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn it_calculates_answer_for_part_1_with_example_input_correctly() {
        assert_eq!(
            Day6 {}
                .solve(PuzzlePart::Part1, "./data/day6/example.txt")
                .expect("Failed to calculate solution"),
            "6"
        );
    }

    #[test]
    fn it_calculates_an_answer_for_part_1_with_real_input() {
        let input_file_path = "./data/day6/input.txt";
        if !Path::new(input_file_path).exists() {
            return;
        }

        Day6 {}
            .solve(PuzzlePart::Part1, input_file_path)
            .expect("Failed to calculate solution");
    }
}
