use std::cmp::Reverse;
use std::collections::HashMap;
use std::io::Error;

fn main() -> std::io::Result<()> {
    let program = std::fs::read_to_string("./day2/input.txt")?;
    let program = program.trim();

    let robot = Robot::new();
    let distance = robot.execute(program)?;

    let optimized_program = robot.optimize_program(program);
    let optimized_distance = robot.execute(&optimized_program)?;

    println!("Distance: {distance}");
    println!("Optimized distance: {optimized_distance}");

    Ok(())
}

struct Robot {
    waypoint_to_index: HashMap<char, usize>,
}

impl Robot {
    fn new() -> Self {
        let waypoints = "roygbv";
        let waypoints_with_index = waypoints
            .chars()
            .enumerate()
            .map(|(index, value)| (value, index));

        Self {
            waypoint_to_index: HashMap::from_iter(waypoints_with_index),
        }
    }

    fn execute(&self, program: &str) -> Result<usize, Error> {
        let count = self.waypoint_to_index.len();

        let mut distance = 0;
        for waypoint in program.chars() {
            let waypoint_index = self.get_waypoint_index(waypoint)?;
            let local_distance = distance % count;
            if waypoint_index == local_distance {
                distance += count;
                continue;
            }

            distance += ((count - local_distance) + waypoint_index) % count;
        }

        Ok(distance)
    }

    fn optimize_program(&self, program: &str) -> String {
        let mut waypoints = program.chars().collect::<Vec<char>>();
        waypoints.sort_unstable_by_key(|&waypoint| Reverse(self.get_waypoint_score(waypoint)));

        waypoints.into_iter().collect()
    }

    fn get_waypoint_index(&self, waypoint: char) -> Result<usize, Error> {
        self.waypoint_to_index
            .get(&waypoint)
            .copied()
            .ok_or_else(|| Error::other(format!("unknown waypoint: {waypoint}")))
    }

    fn get_waypoint_score(&self, waypoint: char) -> usize {
        match self.waypoint_to_index.get(&waypoint).copied() {
            None => 0,
            Some(0) => self.waypoint_to_index.len(),
            Some(x) => x,
        }
    }
}
