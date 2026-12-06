mod parse;

use crate::parse::{Graph, parse_manual};
use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt::Formatter;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let manual = std::fs::read_to_string("./day6/input.txt")?;

    let graph = parse_manual(manual.trim())?;

    let central_light = find_center(&graph)?;

    match central_light {
        None => println!("No central light found"),
        Some(light) => println!("Central light: {light}"),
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

fn find_center(graph: &Graph) -> Result<Option<usize>, DistanceError> {
    let mut distances_by_node: HashMap<usize, usize> = HashMap::new();
    let mut visited: HashSet<usize> = HashSet::new();

    let mut remaining: VecDeque<usize> = VecDeque::new();
    for (&node, neighbors) in graph {
        // Nodes on the border have 3 neighbors or fewer
        if neighbors.len() <= 3 {
            remaining.push_back(node);
            visited.insert(node);
            distances_by_node.insert(node, 0);
        }
    }

    let mut last: Option<usize> = None;
    while let Some(node) = remaining.pop_front() {
        last = Some(node);

        let neighbors = graph.get(&node).ok_or(DistanceError::MissingNode(node))?;
        let distance = distances_by_node
            .get(&node)
            .copied()
            .ok_or(DistanceError::MissingNode(node))?;

        for &neighbor in neighbors {
            if visited.contains(&neighbor) {
                continue;
            }

            distances_by_node.entry(neighbor).or_insert(distance + 1);

            visited.insert(neighbor);
            remaining.push_back(neighbor);
        }
    }

    Ok(last)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compute() {
        let manual = include_str!("./fixtures/manual.txt");
        let graph = parse_manual(manual.trim()).unwrap();

        let center = find_center(&graph).unwrap();
        assert_eq!(center, Some(6));
    }
}
