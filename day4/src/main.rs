fn main() -> std::io::Result<()> {
    let barcodes = std::fs::read_to_string("./day4/input.txt")?;

    let mut sum = 0;
    for barcode in barcodes.lines() {
        sum += compute_print_instructions(barcode)?;
    }

    let giant_barcode_count = compute_print_instructions(&barcodes.replace('\n', ""))?;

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

fn compute_print_instructions(line: &str) -> std::io::Result<usize> {
    let barcode = convert_barcode_to_bitmask(line)?;

    let len = (1..=barcode.len())
        .find(|&len| is_valid_length(&barcode, len))
        .unwrap_or(0);
    Ok(len)
}

fn is_valid_length(barcode: &[u8], length: usize) -> bool {
    let mut pattern = vec![ALL_COLORS; length];
    let chunks = barcode.chunks(length);

    for chunk in chunks {
        for (&barcode_char, pattern_char) in chunk.iter().zip(&mut pattern) {
            *pattern_char &= barcode_char;
            if *pattern_char == 0 {
                return false;
            }
        }
    }

    true
}

fn convert_barcode_to_bitmask(line: &str) -> std::io::Result<Vec<u8>> {
    line.chars().map(char_to_color).collect()
}

fn char_to_color(ch: char) -> std::io::Result<u8> {
    match ch {
        'r' => Ok(RED),
        'o' => Ok(ORANGE),
        'y' => Ok(YELLOW),
        'g' => Ok(GREEN),
        'b' => Ok(BLUE),
        'v' => Ok(VIOLET),
        '?' => Ok(ALL_COLORS),
        _ => Err(std::io::Error::other(format!("unknown character: {ch:?}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
