use std::collections::HashSet;
use std::num::ParseIntError;
use std::str::FromStr;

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

struct Permutations<'a, T> {
    max_length: usize,
    buttons: &'a [T],
    last_index: usize,
    stop_index: usize,
}

impl<'a, T> Permutations<'a, T> {
    fn new(buttons: &'a [T], max_length: usize) -> Self {
        Self {
            buttons,
            max_length,
            last_index: 0,
            stop_index: buttons.len().pow(max_length as u32),
        }
    }
}

impl<'a, T> Iterator for Permutations<'a, T> {
    type Item = Vec<&'a T>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.last_index == self.stop_index {
            return None;
        }

        let mut output: Vec<&'a T> = Vec::with_capacity(self.max_length);
        for digit in 0..self.max_length {
            let index =
                (self.last_index / (self.buttons.len().pow(digit as u32))) % self.buttons.len();
            output.push(&self.buttons[index]);
        }

        self.last_index += 1;
        Some(output)
    }
}

fn compute<'a>(operations: impl IntoIterator<Item = &'a Operation>) -> Result<usize, ParseError> {
    let mut expression = "0".to_owned();
    for operation in operations {
        expression = operation.evaluate(expression)?;
    }

    let value = expression.parse::<usize>()?;
    Ok(value)
}

#[derive(Debug)]
enum ParseError {
    InvalidNumber(ParseIntError),
    UnknownInput(String),
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::InvalidNumber(err) => write!(f, "invalid number: {err}"),
            ParseError::UnknownInput(input) => write!(f, "unknown input: {input}"),
        }
    }
}

impl std::error::Error for ParseError {}

impl From<ParseIntError> for ParseError {
    fn from(err: ParseIntError) -> Self {
        ParseError::InvalidNumber(err)
    }
}

#[derive(Debug)]
enum Operation {
    Value(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

impl Operation {
    fn evaluate(&self, current: String) -> Result<String, ParseIntError> {
        match self {
            Operation::Value(v) => {
                let value = format!("{current}{v}").parse::<usize>()?;
                Ok(value.to_string())
            }
            Operation::Backspace => {
                if current.len() <= 1 {
                    return Ok("0".to_owned());
                }
                Ok(current[..current.len() - 1].to_string())
            }
            Operation::Octal => {
                let value = current.parse::<usize>()?;
                Ok(format!("{value:o}"))
            }
            Operation::Multiply(v) => {
                let parsed = current.parse::<usize>()?;
                Ok((parsed * v).to_string())
            }
            Operation::Divide(v) => {
                let parsed = current.parse::<usize>()?;
                Ok((parsed / v).to_string())
            }
            Operation::Replace(a, b) => Ok(current.replace(&a.to_string(), &b.to_string())),
        }
    }
}

impl FromStr for Operation {
    type Err = ParseError;

    fn from_str(operation: &str) -> Result<Self, Self::Err> {
        let parsed = operation
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .unwrap_or(operation);

        match parsed {
            "bksp" => Ok(Operation::Backspace),
            "oct" => Ok(Operation::Octal),
            multiply if let Some(raw) = multiply.strip_prefix('*') => {
                let value = raw.parse::<usize>()?;
                Ok(Operation::Multiply(value))
            }
            divide if let Some(raw) = divide.strip_prefix('/') => {
                let value = raw.parse::<usize>()?;
                Ok(Operation::Divide(value))
            }
            replace if let Some((a, b)) = replace.split_once("->") => {
                let value_a = a.parse::<usize>()?;
                let value_b = b.parse::<usize>()?;
                Ok(Operation::Replace(value_a, value_b))
            }
            value if let Ok(parsed) = value.parse::<usize>() => Ok(Operation::Value(parsed)),
            _ => Err(ParseError::UnknownInput(operation.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_sequence(sequence: &str) -> Result<Vec<Operation>, ParseError> {
        let operations: Vec<Operation> = sequence
            .split_inclusive(']')
            .map(str::parse)
            .collect::<Result<_, ParseError>>()?;

        Ok(operations)
    }

    macro_rules! compute {
        ($name:ident, $formula:expr, $expected:expr) => {
            #[test]
            fn $name() {
                let operations = parse_sequence($formula).unwrap();
                assert_eq!(compute(&operations).unwrap(), $expected);
            }
        };
    }

    compute!(a0, "", 0);
    compute!(a1, "[9][oct][bksp]", 1);
    compute!(a2, "[9][/2][/2]", 2);
    compute!(a3, "[9][/2]", 4);
    compute!(a4, "[9][oct][/2]", 5);
    compute!(a5, "[9][*9][bksp]", 8);
    compute!(a6, "[9]", 9);
    compute!(a7, "[9][oct]", 11);
    compute!(a8, "[9][oct][oct]", 13);
    compute!(a9, "[9][/2][*9]", 36);
    compute!(a10, "[9][*9][/2]", 40);
    compute!(a11, "[9][9][/2]", 49);
    compute!(a12, "[9][*9]", 81);
    compute!(a13, "[9][*9][1->9]", 89);
    compute!(a14, "[9][9]", 99);
    compute!(a15, "[9][oct][9]", 119);
    compute!(a16, "[9][*9][oct]", 121);
    compute!(a17, "[9][9][oct]", 143);
    compute!(a18, "[9][*9][*9]", 729);
    compute!(a19, "[9][*9][9]", 819);
    compute!(a20, "[9][9][*9]", 891);
    compute!(a21, "[9][9][9]", 999);
    compute!(a22, "[5][0->1]", 5);
}
