use std::collections::{HashMap, HashSet};

fn main() -> std::io::Result<()> {
    let map = std::fs::read_to_string("./day3/input.txt")?;
    let map = map.trim();

    let count = compute_squares(map);
    println!("Count of squares: {count}");

    Ok(())
}

fn compute_squares(map: &str) -> usize {
    let mut trees: HashSet<[usize; 2]> = HashSet::new();
    let mut trees_by_lines: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut trees_by_columns: HashMap<usize, Vec<usize>> = HashMap::new();

    for (line_index, line) in map.lines().enumerate() {
        for (cell_index, cell) in line.chars().enumerate() {
            if cell != '#' {
                continue;
            }

            trees.insert([line_index, cell_index]);

            let line_entry = trees_by_lines.entry(line_index).or_insert(Vec::new());
            line_entry.push(cell_index);

            let column_entry = trees_by_columns.entry(cell_index).or_insert(Vec::new());
            column_entry.push(line_index);
        }
    }

    let mut squares = 0;
    for tree in &trees {
        let [line, column] = tree.clone();

        let column_candidates_from_line =
            trees_by_lines.get(&line).get_or_insert(&Vec::new()).clone();
        for column_candidate in column_candidates_from_line {
            if column_candidate <= column {
                continue;
            }

            let line_candidates_from_column = trees_by_columns
                .get(&column)
                .get_or_insert(&Vec::new())
                .clone();
            for line_candidate in line_candidates_from_column {
                if line_candidate <= line {
                    continue;
                }

                // If not square
                if line_candidate - line != column_candidate - column {
                    continue;
                }

                if !trees.contains(&[line_candidate, column_candidate]) {
                    continue;
                }

                squares += 1;
            }
        }
    }

    squares
}

#[cfg(test)]
mod tests {
    use crate::compute_squares;

    #[test]
    fn test_squares() {
        let files = [
            (include_str!("fixtures/a.txt"), 1),
            (include_str!("fixtures/b.txt"), 1),
            (include_str!("fixtures/c.txt"), 1),
            (include_str!("fixtures/d.txt"), 1),
            (include_str!("fixtures/e.txt"), 2),
            (include_str!("fixtures/f.txt"), 2),
            (include_str!("fixtures/g.txt"), 2),
            (include_str!("fixtures/h.txt"), 2),
            (include_str!("fixtures/i.txt"), 5),
            (include_str!("fixtures/j.txt"), 30),
        ];

        for (file, expected) in files {
            let count = compute_squares(file.trim());

            assert_eq!(count, expected);
        }
    }
}
