use std::collections::HashMap;
use std::io::Error;

fn main() -> std::io::Result<()> {
    let program = std::fs::read_to_string("./day2/input.txt")?;

    let robot = Robot::new();
    let distance = robot.execute(program.trim())?;

    println!("Distance: {distance}");

    Ok(())
}

struct Robot {
    waypoint_to_index: HashMap<char, usize>,
    waypoints_count: usize,
}

impl Robot {
    fn new() -> Robot {
        let waypoints = "roygbv";
        let chars_with_index = waypoints
            .chars()
            .enumerate()
            .map(|(index, value)| (value, index));

        Robot {
            waypoint_to_index: HashMap::from_iter(chars_with_index),
            waypoints_count: waypoints.len(),
        }
    }

    fn execute(&self, program: &str) -> Result<usize, Error> {
        let mut distance = 0;
        for char in program.chars() {
            let char_index = self.get_char_index(char)?;
            let local_distance = distance % self.waypoints_count;
            if char_index == local_distance {
                distance += self.waypoints_count;
                continue
            }

            distance += ((self.waypoints_count - local_distance) + char_index) % self.waypoints_count;
        }

        Ok(distance)
    }

    fn get_char_index(&self, char: char) -> Result<usize, Error> {
        match self.waypoint_to_index.get(&char) {
            None => Err(Error::other(format!("unknown waypoint: {char}"))),
            Some(x) => Ok(x.to_owned()),
        }
    }
}
