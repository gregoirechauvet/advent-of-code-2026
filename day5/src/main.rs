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
            let value = compute(combination)?;
            unique_values.insert(value);
        }
    }

    let sum = unique_values.iter().sum::<usize>();
    println!("Sum of all unique reachable digits: {sum}");

    Ok(())
}
