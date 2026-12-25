use std::collections::{HashMap, HashSet};

use itertools::Itertools;
use z3::{SatResult, Solver, ast::Int};

type CoordinateValue = i64;

#[derive(Debug, Clone, Copy)]
struct Coordinate {
    x: CoordinateValue,
    y: CoordinateValue,
}

impl Coordinate {
    fn new(x: CoordinateValue, y: CoordinateValue) -> Self {
        Self { x, y }
    }
}

fn parse_connections(line: &str) -> (usize, Vec<usize>) {
    let mut numbers: Vec<usize> = line
        .split(|c| c == '-' || c == ',')
        .into_iter()
        .map(|s| s.parse::<usize>().unwrap())
        .collect();

    let first = numbers.swap_remove(0);
    (first, numbers)
}

fn create_map(
    lines: &[&str],
) -> (HashMap<usize, HashSet<usize>>, Coordinate, Coordinate, Coordinate) {
    let mut map: HashMap<usize, HashSet<usize>> = HashMap::new();

    let mut line_iterator = lines.iter();

    while let Some(line) = line_iterator.next() {
        if line.is_empty() {
            break;
        }

        let (first, connected) = parse_connections(line);
        let set = map.entry(first).or_default();
        set.extend(&connected);

        for conn in connected {
            let set = map.entry(conn).or_default();
            set.insert(first);
        }
    }

    let (x_1, y_1) = line_iterator
        .next()
        .unwrap()
        .split(',')
        .map(|s| s.parse::<CoordinateValue>().unwrap())
        .next_tuple()
        .unwrap();
    let (x_2, y_2) = line_iterator
        .next()
        .unwrap()
        .split(',')
        .map(|s| s.parse::<CoordinateValue>().unwrap())
        .next_tuple()
        .unwrap();
    let (x_3, y_3) = line_iterator
        .next()
        .unwrap()
        .split(',')
        .map(|s| s.parse::<CoordinateValue>().unwrap())
        .next_tuple()
        .unwrap();

    let c_1 = Coordinate::new(x_1, y_1);
    let c_2 = Coordinate::new(x_2, y_2);
    let c_3 = Coordinate::new(x_3, y_3);

    (map, c_1, c_2, c_3)
}

fn walk_queue(map: &HashMap<usize, HashSet<usize>>, queue: &[usize]) -> HashSet<usize> {
    let mut walked_to = HashSet::new();

    for light in queue {
        walked_to.extend(&map[light]);
    }

    walked_to
}

fn find_central_node(lines: &[&str]) -> usize {
    let (map, _, _, _) = create_map(lines);

    let mut shortest_distance: usize = usize::MAX;
    let mut central_node: usize = 0;
    for start in map.keys() {
        let mut current_distance = 1;
        let mut reached_lights: HashSet<usize> = map[start].clone();
        reached_lights.insert(*start);

        let mut queue: Vec<usize> = map[start].iter().map(|v| *v).collect();
        while reached_lights.len() < map.keys().len() {
            let walked_to = walk_queue(&map, &queue);
            current_distance += 1;
            queue.clear();
            for light in walked_to {
                if reached_lights.insert(light) {
                    queue.push(light);
                }
            }
        }
        if current_distance < shortest_distance {
            shortest_distance = current_distance;
            central_node = *start;
        }
    }

    central_node
}

fn distance_between(
    map: &HashMap<usize, HashSet<usize>>,
    start: usize,
    end: usize,
) -> CoordinateValue {
    let mut reached_lights: HashSet<usize> = map[&start].clone();
    let mut queue: Vec<usize> = map[&start].iter().map(|v| *v).collect();
    let mut current_distance = 1;

    while !reached_lights.contains(&end) {
        let walked_to = walk_queue(&map, &queue);
        current_distance += 1;
        queue.clear();
        for light in walked_to {
            if reached_lights.insert(light) {
                queue.push(light);
            }
        }
    }

    current_distance
}

fn z3_abs(value: &Int) -> Int {
    value.ge(0).ite(value, &(-value))
}

fn find_coordinate(lines: &[&str]) {
    let (map, c_1, c_2, c_3) = create_map(lines);

    let end: usize = if map.contains_key(&2026) { 2026 } else { 7 };

    let distance_to_1 = distance_between(&map, 1, end);
    let distance_to_2 = distance_between(&map, 2, end);
    let distance_to_3 = distance_between(&map, 3, end);

    let x = Int::new_const("x");
    let y = Int::new_const("y");

    let solver = Solver::new();
    solver.assert((z3_abs(&(&x - c_1.x)) + z3_abs(&(&y - c_1.y))).eq(distance_to_1));
    solver.assert((z3_abs(&(&x - c_2.x)) + z3_abs(&(&y - c_2.y))).eq(distance_to_2));
    solver.assert((z3_abs(&(&x - c_3.x)) + z3_abs(&(&y - c_3.y))).eq(distance_to_3));

    match solver.check() {
        SatResult::Sat => {
            let model = solver.get_model().unwrap();

            let result_x = model.eval(&x, true).unwrap();
            let result_y = model.eval(&y, true).unwrap();

            println!("Point {end} coordinate: {result_x},{result_y}");
        }
        _ => println!("No solution"),
    }
}

pub fn run(lines: &[&str]) {
    let central_node = find_central_node(lines);
    println!("Central node is {central_node}");
    find_coordinate(lines);
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn test_parse_connections() {
        let (first, numbers) = parse_connections("7-8");
        assert_eq!(first, 7);
        assert_eq!(numbers, vec![8]);

        let (first, numbers) = parse_connections("5-7,6,2");
        assert_eq!(first, 5);
        assert_eq!(numbers.into_iter().collect::<HashSet<_>>(), HashSet::from([7, 6, 2]));
    }
}
