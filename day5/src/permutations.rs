pub struct Permutations<'a, T> {
    max_length: usize,
    buttons: &'a [T],
    last_index: usize,
    stop_index: usize,
}

impl<'a, T> Permutations<'a, T> {
    pub fn new(buttons: &'a [T], max_length: usize) -> Self {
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
