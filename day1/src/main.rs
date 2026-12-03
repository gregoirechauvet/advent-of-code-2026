use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Error, Read};

fn main() -> std::io::Result<()> {
    let file = File::open("./day1/input.txt")?;
    let mut buf_reader = BufReader::new(file);
    let mut contents = String::new();
    buf_reader.read_to_string(&mut contents)?;

    let mut number_count: HashMap<&str, u16> = HashMap::new();
    for line in contents.lines() {
        let opt_value = number_count.get(line);

        let new_count = match opt_value {
            Some(x) => x + 1,
            None => 1
        };
        number_count.insert(line, new_count);
    }

    let number_occurrences: Vec<(&str, u16)> = number_count.into_iter().collect();

    let top_three = compute_top_three(number_occurrences.to_owned()).map_err(|e| Error::other(e))?;
    let bottom_three = compute_bottom_three(number_occurrences.to_owned()).map_err(|e| Error::other(e))?;

    let top_result = top_three.iter().fold(1, |acc, value| acc * value);
    let bottom_result = bottom_three.iter().fold(1, |acc, value| acc * value);
    println!("Top three sum: {}", top_result);
    println!("Bottom three sum: {}", bottom_result);

    Ok(())
}

fn compute_top_three(mut number_occurrences: Vec<(&str, u16)>) -> Result<[i32; 3], std::num::ParseIntError> {
    number_occurrences.sort_by(|(_, a), (_, b)| b.cmp(a));

    let one = number_occurrences[0].0.parse()?;
    let two = number_occurrences[1].0.parse()?;
    let three = number_occurrences[2].0.parse()?;

    Ok([one, two, three])
}

fn compute_bottom_three(mut number_occurrences: Vec<(&str, u16)>) -> Result<[i32; 3], std::num::ParseIntError> {
    number_occurrences.sort_by(|(_, a), (_, b)| a.cmp(b));

    let one = number_occurrences[0].0.parse()?;
    let two = number_occurrences[1].0.parse()?;
    let three = number_occurrences[2].0.parse()?;

    Ok([one, two, three])
}
