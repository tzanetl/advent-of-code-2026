use std::collections::HashMap;

pub fn run(lines: &[&str]) {
    let mut counter: HashMap<usize, usize> = HashMap::new();

    for line in lines {
        let id = line.parse::<usize>().unwrap();
        counter.entry(id).and_modify(|entry| *entry += 1).or_insert(1);
    }
    let mut pairs: Vec<(&usize, &usize)> = counter.iter().collect();
    pairs.sort_by_key(|item| item.1);

    let result_1: usize = pairs[(pairs.len() - 3)..].iter().fold(1, |acc, item| acc * item.0);
    println!("Result for part 1: {}", result_1);

    let result_2: usize = pairs[..3].iter().fold(1, |acc, item| acc * item.0);
    println!("Result for part 1: {}", result_2);
}
