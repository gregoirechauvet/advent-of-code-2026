mod operation;
mod permutations;

use crate::operation::{Operation, ParseError, compute};
use crate::permutations::Permutations;
use std::collections::HashSet;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let microwave = std::fs::read_to_string("./day5/input.txt")?;
    let buttons: Vec<Operation> = microwave
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, ParseError>>()?;

    let mut unique_values: HashSet<usize> = HashSet::new();

    for max_length in 0..=3 {
        let combinations = Permutations::new(&buttons, max_length);
        for combination in combinations {
            let value = compute(combination, None)?;
            unique_values.insert(value);
        }
    }

    let sum = unique_values.iter().sum::<usize>();
    println!("Sum of all unique reachable digits: {sum}");

    let all_combinations = search_for_possible_combinations(&buttons, 9999)?;
    println!(
        "Sum of all combinations: {}",
        all_combinations.iter().sum::<usize>()
    );

    Ok(())
}

fn search_for_possible_combinations(
    operations: &[Operation],
    threshold: usize,
) -> Result<HashSet<usize>, ParseError> {
    let mut visited: HashSet<usize> = HashSet::new();
    let mut remaining: Vec<usize> = vec![0];

    while let Some(item) = remaining.pop() {
        for operation in operations {
            let value = compute(vec![operation], Some(item))?;
            if value > threshold {
                continue;
            }

            if !visited.contains(&value) {
                remaining.push(value);
            }
        }

        visited.insert(item);
    }

    Ok(visited)
}
