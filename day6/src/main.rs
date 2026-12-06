mod parse;

use crate::parse::parse_manual;
use std::cmp::min;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt::Formatter;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let manual = std::fs::read_to_string("./day6/input.txt")?;

    let graph = parse_manual(manual.trim())?;

    let mut central_light: Option<(&usize, usize)> = None;
    for light in graph.keys() {
        let distances = compute_distances(&graph, light)?;
        let sum = distances.values().sum::<usize>();
        match central_light {
            Some((_, value)) => {
                if value > sum {
                    central_light = Some((light, sum))
                }
            }
            None => central_light = Some((light, sum)),
        }
    }

    match central_light {
        None => println!("No central light found"),
        Some((light, _)) => println!("Central light: {light}"),
    }

    Ok(())
}

#[derive(Debug)]
enum DistanceError {
    MissingNode(usize),
}

impl std::fmt::Display for DistanceError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            DistanceError::MissingNode(node) => write!(f, "missing node: {node}"),
        }
    }
}

impl std::error::Error for DistanceError {}

fn compute_distances(
    graph: &HashMap<usize, Vec<usize>>,
    from: &usize,
) -> Result<HashMap<usize, usize>, DistanceError> {
    let mut distances_by_node: HashMap<usize, usize> = HashMap::from([(*from, 0)]);
    let mut visited: HashSet<usize> = HashSet::from([*from]);

    let mut remaining: VecDeque<&usize> = VecDeque::from([from]);
    while let Some(node) = remaining.pop_front() {
        let neighbors = match graph.get(node) {
            Some(v) => v,
            None => {
                return Err(DistanceError::MissingNode(*node));
            }
        };
        let distance = match distances_by_node.get(node) {
            Some(v) => *v,
            None => {
                return Err(DistanceError::MissingNode(*node));
            }
        };

        for neighbor in neighbors {
            if visited.contains(neighbor) {
                continue;
            }

            distances_by_node
                .entry(*neighbor)
                .and_modify(|existing| *existing = min(*existing, distance + 1))
                .or_insert(distance + 1);

            visited.insert(*neighbor);
            remaining.push_back(neighbor);
        }
    }

    Ok(distances_by_node)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compute() {
        let manual = include_str!("./fixtures/manual.txt");
        let graph = parse_manual(manual.trim()).unwrap();

        let distances = compute_distances(&graph, &1).unwrap();
        let expected = HashMap::from([
            (1, 0),
            (6, 1),
            (4, 1),
            (3, 1),
            (9, 2),
            (8, 2),
            (5, 2),
            (2, 3),
            (7, 3),
        ]);

        assert_eq!(distances, expected);
    }
}
