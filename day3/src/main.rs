use std::collections::{HashMap, HashSet};

fn main() -> std::io::Result<()> {
    let map = std::fs::read_to_string("./day3/input.txt")?;
    let map = map.trim();

    let (square_count, diagonal_square_count) = compute_squares(map);
    println!("Count of squares: {square_count}");
    println!("Count of squares in diagonal: {diagonal_square_count}");

    Ok(())
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
struct Pos {
    row: usize,
    col: usize,
}

fn compute_squares(map: &str) -> (usize, usize) {
    let mut trees: HashSet<Pos> = HashSet::new();
    let mut trees_by_rows: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut ordered_trees: Vec<Pos> = Vec::new();

    for (row_index, line) in map.lines().enumerate() {
        for (col_index, cell) in line.chars().enumerate() {
            if cell != '#' {
                continue;
            }

            let pos = Pos {
                row: row_index,
                col: col_index,
            };
            trees.insert(pos);
            ordered_trees.push(pos);

            let line_entry = trees_by_rows.entry(row_index).or_default();
            line_entry.push(col_index);
        }
    }

    let mut squares = 0;
    for tree in &trees {
        let &Pos { row, col } = tree;

        let column_candidates = trees_by_rows
            .get(&row)
            .map(Vec::as_slice)
            .unwrap_or_default();
        for &column_candidate in column_candidates {
            if column_candidate <= col {
                continue;
            }

            let row_candidate = row + column_candidate - col;

            if !trees.contains(&Pos {
                row: row_candidate,
                col,
            }) {
                continue;
            }

            if !trees.contains(&Pos {
                row: row_candidate,
                col: column_candidate,
            }) {
                continue;
            }

            squares += 1;
        }
    }

    let mut diagonal_squares = 0;
    for (index, tree) in ordered_trees.iter().enumerate() {
        let remaining_trees = &ordered_trees[index + 1..];
        for candidate in remaining_trees {
            if candidate.col <= tree.col {
                continue;
            }

            let row_offset = candidate.row - tree.row;
            let col_offset = candidate.col - tree.col;

            let Some(left_col) = tree.col.checked_sub(row_offset) else {
                continue;
            };

            // Out of bounds
            if row_offset > tree.col {
                continue;
            }

            if !trees.contains(&Pos {
                row: tree.row + col_offset,
                col: left_col,
            }) {
                continue;
            }

            if !trees.contains(&Pos {
                row: tree.row + col_offset + row_offset,
                col: left_col + col_offset,
            }) {
                continue;
            }

            diagonal_squares += 1;
        }
    }

    (squares, diagonal_squares)
}

#[cfg(test)]
mod tests {
    use crate::compute_squares;

    macro_rules! square_tests {
        ($($name:ident: ($path:expr, $expected:expr)),* $(,)?) => {
            $(
                #[test]
                fn $name() {
                    let input = include_str!($path);
                    assert_eq!(compute_squares(input.trim()), $expected);
                }
            )*
        };
    }

    square_tests! {
        fixture_a: ("fixtures/a.txt", (1, 1)),
        fixture_b: ("fixtures/b.txt", (1, 1)),
        fixture_c: ("fixtures/c.txt", (1, 1)),
        fixture_d: ("fixtures/d.txt", (1, 5)),
        fixture_e: ("fixtures/e.txt", (2, 2)),
        fixture_f: ("fixtures/f.txt", (2, 2)),
        fixture_g: ("fixtures/g.txt", (2, 4)),
        fixture_h: ("fixtures/h.txt", (2, 3)),
        fixture_i: ("fixtures/i.txt", (5, 6)),
        fixture_j: ("fixtures/j.txt", (30, 50)),
        fixture_k: ("fixtures/k.txt", (5, 6)),
        fixture_l: ("fixtures/l.txt", (91, 196)),
        fixture_m: ("fixtures/m.txt", (0, 6)),
    }
}
