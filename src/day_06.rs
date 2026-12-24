use std::collections::{HashMap, HashSet};

fn parse_connections(line: &str) -> (usize, Vec<usize>) {
    let mut numbers: Vec<usize> = line
        .split(|c| c == '-' || c == ',')
        .into_iter()
        .map(|s| s.parse::<usize>().unwrap())
        .collect();

    let first = numbers.swap_remove(0);
    (first, numbers)
}

fn create_map(lines: &[&str]) -> HashMap<usize, HashSet<usize>> {
    let mut map: HashMap<usize, HashSet<usize>> = HashMap::new();

    for line in lines {
        let (first, connected) = parse_connections(line);
        let set = map.entry(first).or_default();
        set.extend(&connected);

        for conn in connected {
            let set = map.entry(conn).or_default();
            set.insert(first);
        }
    }
    map
}

fn walk_queue(map: &HashMap<usize, HashSet<usize>>, queue: &[usize]) -> HashSet<usize> {
    let mut walked_to = HashSet::new();

    for light in queue {
        walked_to.extend(&map[light]);
    }

    walked_to
}

fn find_central_node(lines: &[&str]) -> usize {
    let map = create_map(lines);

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

pub fn run(lines: &[&str]) {
    let central_node = find_central_node(lines);
    println!("Central node is {central_node}");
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
