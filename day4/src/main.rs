use std::io::Error;

fn main() -> std::io::Result<()> {
    let barcodes = std::fs::read_to_string("./day4/input.txt")?;

    let mut sum = 0;
    for barcode in barcodes.lines() {
        sum += compute_print_instructions(barcode)?;
    }

    let giant_barcode_count = compute_print_instructions(&barcodes.replace("\n", ""))?;

    println!("Sum: {sum}");
    println!("Giant barcode: {giant_barcode_count}");

    Ok(())
}

const RED: u8 = 0b0000_0001;
const ORANGE: u8 = 0b0000_0010;
const YELLOW: u8 = 0b0000_0100;
const GREEN: u8 = 0b0000_1000;
const BLUE: u8 = 0b0001_0000;
const VIOLET: u8 = 0b0010_0000;

const ALL_COLORS: u8 = RED | ORANGE | YELLOW | GREEN | BLUE | VIOLET;

fn compute_print_instructions(line: &str) -> Result<usize, Error> {
    let barcode_bitmask = convert_barcode_to_bitmask(line)?;

    let mut instructions_length = 1;
    loop {
        let mut pattern = vec![ALL_COLORS; instructions_length];
        let chunks = barcode_bitmask.chunks(instructions_length);

        let mut is_pattern_valid = true;
        for chunk in chunks {
            for (index, &barcode_char) in chunk.iter().enumerate() {
                if !is_pattern_valid || barcode_char == ALL_COLORS {
                    continue;
                }

                let pattern_char = pattern.get_mut(index).unwrap();

                let is_valid = barcode_char & *pattern_char == barcode_char;
                if is_valid {
                    *pattern_char = *pattern_char & barcode_char;
                }

                if !is_valid {
                    is_pattern_valid = false;
                }
            }
        }

        if is_pattern_valid {
            return Ok(instructions_length);
        }

        instructions_length += 1;
    }
}

fn convert_barcode_to_bitmask(line: &str) -> Result<Vec<u8>, Error> {
    let mut output = Vec::new();
    for char in line.chars() {
        let color = char_to_color(char)?;

        output.push(color);
    }

    Ok(output)
}

fn char_to_color(ch: char) -> Result<u8, Error> {
    match ch {
        'r' => Ok(RED),
        'o' => Ok(ORANGE),
        'y' => Ok(YELLOW),
        'g' => Ok(GREEN),
        'b' => Ok(BLUE),
        'v' => Ok(VIOLET),
        '?' => Ok(ALL_COLORS),
        _ => Err(Error::other("unknown character")),
    }
}

#[cfg(test)]
mod tests {
    use crate::compute_print_instructions;

    macro_rules! compute {
        ($name:ident, $line:expr, $expected:expr) => {
            #[test]
            fn $name() {
                assert_eq!(compute_print_instructions($line).unwrap(), $expected);
            }
        };
    }

    compute!(rgb, "rgbrgbrgbr", 3);
    compute!(rv, "?rv", 2);
    compute!(oxxv, "o??v???y", 5);
    compute!(xxbg, "??bg?v??", 4);
    compute!(xxbx, "??b?????", 1);
    compute!(xxx, "???", 1);
}
