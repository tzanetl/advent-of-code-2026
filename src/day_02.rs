use std::iter::Cycle;

type Waypoint = char;
type Route = Cycle<std::vec::IntoIter<Waypoint>>;

struct Robot {
    route: Route,
    distance: usize,
}

impl Robot {
    fn new(route: &str) -> Self {
        let waypoints: Vec<Waypoint> = route.chars().collect();
        Self { route: waypoints.into_iter().cycle(), distance: 0 }
    }

    fn walk_to(&mut self, waypoint: Waypoint) {
        loop {
            self.distance += 1;
            if self.route.next().unwrap() == waypoint {
                break;
            }
        }
    }

    fn announce_distance(&self) {
        println!("Robot has walked for {}", self.distance);
    }
}

fn walk_route(line: &str) {
    let mut robot = Robot::new("oygbvr");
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
