use std::collections::HashMap;
use std::io::Error;

fn main() -> std::io::Result<()> {
    let program = std::fs::read_to_string("./day2/input.txt")?;

    let robot = Robot::new();
    let distance = robot.execute(program.trim())?;

    let optimized_program = robot.optimize_program(program.trim());
    let optimized_distance = robot.execute(optimized_program.as_str())?;

    println!("Distance: {distance}");
    println!("Optimized distance: {optimized_distance}");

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
                continue;
            }

            distance +=
                ((self.waypoints_count - local_distance) + char_index) % self.waypoints_count;
        }

        Ok(distance)
    }

    fn optimize_program(&self, program: &str) -> String {
        let mut chars = program
            .chars()
            .map(|x| (x, self.get_char_score(x)))
            .collect::<Vec<(char, usize)>>();
        chars.sort_by(|(_, a_score), (_, b_score)| b_score.cmp(a_score));

        chars.iter().map(|(x, _)| x).collect()
    }

    fn get_char_index(&self, char: char) -> Result<usize, Error> {
        match self.waypoint_to_index.get(&char) {
            None => Err(Error::other(format!("unknown waypoint: {char}"))),
            Some(x) => Ok(x.to_owned()),
        }
    }

    fn get_char_score(&self, char: char) -> usize {
        match self.waypoint_to_index.get(&char) {
            None => 0,
            Some(x) if x.to_owned() > 0 => x.to_owned(),
            _ => self.waypoints_count,
        }
    }
}
