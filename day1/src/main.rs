use std::collections::HashMap;
use std::io::Error;

fn main() -> std::io::Result<()> {
    let contents = std::fs::read_to_string("./day1/input.txt")?;

    let mut number_count: HashMap<&str, usize> = HashMap::new();
    for line in contents.lines() {
        *number_count.entry(line).or_insert(0) += 1;
    }

    let mut number_occurrences: Vec<(&str, usize)> = number_count.into_iter().collect();

    let top_three = compute_top_three(&mut number_occurrences).map_err(Error::other)?;
    let bottom_three = compute_bottom_three(&mut number_occurrences).map_err(Error::other)?;

    let top_result = top_three.iter().product::<i32>();
    let bottom_result = bottom_three.iter().product::<i32>();
    println!("Top three product: {top_result}");
    println!("Bottom three product: {bottom_result}");

    Ok(())
}

fn compute_top_three(
    number_occurrences: &mut [(&str, usize)],
) -> Result<[i32; 3], std::num::ParseIntError> {
    number_occurrences.sort_by(|(_, a), (_, b)| b.cmp(a));

    let one = number_occurrences[0].0.parse()?;
    let two = number_occurrences[1].0.parse()?;
    let three = number_occurrences[2].0.parse()?;

    Ok([one, two, three])
}

fn compute_bottom_three(
    number_occurrences: &mut [(&str, usize)],
) -> Result<[i32; 3], std::num::ParseIntError> {
    number_occurrences.sort_by(|(_, a), (_, b)| a.cmp(b));

    let one = number_occurrences[0].0.parse()?;
    let two = number_occurrences[1].0.parse()?;
    let three = number_occurrences[2].0.parse()?;

    Ok([one, two, three])
}
