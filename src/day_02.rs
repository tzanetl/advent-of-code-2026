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

pub fn run(lines: &[&str]) {
    for line in lines {
        walk_route(line);
    }
}
