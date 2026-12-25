use std::collections::{HashMap, VecDeque};

#[derive(Debug, Clone, Copy)]
enum Instruction<'a> {
    // A is at 10606,13707
    At(isize, isize),
    // B is +17,-161 from A
    From(isize, isize, &'a str),
    // D is between E and B
    Between(&'a str, &'a str),
}

#[derive(Debug)]
struct Location {
    x: isize,
    y: isize,
}

#[derive(Debug)]
struct Scanner<'a> {
    source: &'a [&'a str],
    index: usize,
}

impl<'a> Scanner<'a> {
    fn new(source: &'a [&'a str]) -> Self {
        Self { source, index: 0 }
    }

    fn is_at_end(&self) -> bool {
        self.index >= self.source.len()
    }

    fn scan_next(&mut self) -> Option<(&'a str, Instruction<'a>)> {
        if self.is_at_end() {
            return None;
        }

        let parts: Vec<_> = self.source[self.index].split(' ').collect();

        let instruction: Instruction = match parts[2] {
            "at" => {
                let (x_s, y_s) = parts[3].split_once(',').unwrap();
                let x = x_s.parse::<isize>().unwrap();
                let y = y_s.parse::<isize>().unwrap();
                Instruction::At(x, y)
            }
            "between" => Instruction::Between(parts[3], parts[5]),
            _ => {
                let (x_s, y_s) = parts[2].split_once(',').unwrap();
                let x = x_s.parse::<isize>().unwrap();
                let y = y_s.parse::<isize>().unwrap();
                Instruction::From(x, y, parts[4])
            }
        };
        self.index += 1;
        Some((parts[0], instruction))
    }
}

fn scan_instructions<'a>(
    lines: &'a [&'a str],
    target: &str,
) -> (HashMap<&'a str, Instruction<'a>>, Instruction<'a>) {
    let mut scanner = Scanner::new(lines);
    let mut instructions: HashMap<_, _> = std::iter::from_fn(|| scanner.scan_next()).collect();
    let target_instruction = instructions.remove(target).unwrap();
    (instructions, target_instruction)
}

fn push_back_unique<T: std::cmp::PartialEq>(queue: &mut VecDeque<T>, value: T) {
    if !queue.contains(&value) {
        queue.push_back(value);
    }
}

fn instruction_to_location(
    target_instruction: Instruction,
    locations: &HashMap<&str, Location>,
) -> Location {
    match target_instruction {
        Instruction::From(x, y, from) => {
            let location = &locations[from];
            let x = location.x + x;
            let y = location.y + y;
            Location { x, y }
        }
        Instruction::Between(left, right) => {
            let location_left = &locations[left];
            let location_right = &locations[right];
            let x = (location_left.x + location_right.x) / 2;
            let y = (location_left.y + location_right.y) / 2;
            Location { x, y }
        }
        Instruction::At(x, y) => Location { x, y },
    }
}

fn find_target(lines: &[&str], target: &str) -> Location {
    let (instructions, target_instruction) = scan_instructions(lines, target);

    let mut queue = match target_instruction {
        Instruction::At(x, y) => return Location { x, y },
        Instruction::From(_, _, from) => VecDeque::from([from]),
        Instruction::Between(left, right) => VecDeque::from([left, right]),
    };

    let mut locations: HashMap<&str, Location> = HashMap::new();

    while let Some(name) = queue.pop_front() {
        if locations.contains_key(name) {
            continue;
        }

        match instructions[name] {
            Instruction::At(x, y) => {
                locations.insert(name, Location { x, y });
            }
            Instruction::From(x, y, from) => {
                if let Some(location) = locations.get(from) {
                    let x = location.x + x;
                    let y = location.y + y;
                    locations.insert(name, Location { x, y });
                } else {
                    push_back_unique(&mut queue, from);
                    push_back_unique(&mut queue, name);
                }
            }
            Instruction::Between(left, right) => {
                if let Some(location_left) = locations.get(left)
                    && let Some(location_right) = locations.get(right)
                {
                    let x = (location_left.x + location_right.x) / 2;
                    let y = (location_left.y + location_right.y) / 2;
                    locations.insert(name, Location { x, y });
                } else {
                    for qn in [left, right, name] {
                        if !locations.contains_key(qn) {
                            push_back_unique(&mut queue, qn);
                        }
                    }
                }
            }
        }
    }

    instruction_to_location(target_instruction, &locations)
}

pub fn run(lines: &[&str]) {
    let location = find_target(lines, "SHOVEL");
    println!("Shovel is at {},{}", location.x, location.y);
}
