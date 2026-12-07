use std::collections::HashMap;

type Waypoint = char;

#[derive(Debug)]
struct Robot {
    distance: usize,
    position: usize,
}

impl Robot {
    fn new() -> Self {
        Self { distance: 0, position: 0 }
    }

    fn next_position(&self, waypoint: Waypoint) -> usize {
        match waypoint {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("Unknown waypoint"),
        }
    }

    fn walk_to(&mut self, waypoint: Waypoint) {
        let next_position = self.next_position(waypoint);
        if next_position == self.position {
            self.distance += 6;
            return;
        }
        self.distance += (6 + next_position - self.position).rem_euclid(6);
        self.position = next_position;
    }

    fn walk_loop(&mut self, waypoint: Waypoint, n_loops: usize) {
        // Take Step between waypoint types
        let next_position = self.next_position(waypoint);
        let first_distance = if next_position == self.position {
            6
        } else {
            (6 + next_position - self.position).rem_euclid(6)
        };
        self.distance += first_distance;
        self.position = next_position;
        if n_loops == 1 {
            return;
        }
        self.distance += 6 * (n_loops - 1);
    }

    fn announce_distance(&self) {
        println!("Robot has walked for {}", self.distance);
    }
}

fn walk_route(line: &str) {
    let mut robot = Robot::new();
    for waypoint in line.chars() {
        robot.walk_to(waypoint);
    }
    robot.announce_distance();
}

fn walk_route_longest(line: &str) {
    let mut counter: HashMap<char, usize> = HashMap::new();

    for c in line.chars() {
        counter.entry(c).and_modify(|e| *e += 1).or_insert(1);
    }

    let mut robot = Robot::new();
    for waypoint in ['r', 'v', 'b', 'g', 'y', 'o'] {
        let Some(n_loops) = counter.get(&waypoint) else { continue };
        robot.walk_loop(waypoint, *n_loops);
    }
    robot.announce_distance();
}

pub fn run(lines: &[&str]) {
    for line in lines {
        #[cfg(debug_assertions)]
        println!("Route: {line}");
        walk_route(line);
        walk_route_longest(line);
    }
}
