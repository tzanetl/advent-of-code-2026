fn generate_password(seed: &str, start: usize, length: usize) -> String {
    let mut stump = seed.to_owned();

    let mut index: usize = 0;

    loop {
        #[cfg(debug_assertions)]
        {
            println!("Step {}", index + 1);
            println!("{stump}");
            let start = " ".repeat(index);
            let pointer = "^".repeat(index + 1);
            println!("{start}{pointer}");
        }
        let new_section = &&stump[index..(2 * index + 1)].to_string();
        stump.extend(new_section.chars().rev());

        #[cfg(debug_assertions)]
        {
            let start = " ".repeat(stump.len() - index - 1);
            let pointer = "v".repeat(index + 1);
            println!("{start}{pointer}");
            println!("{stump}\n");
        }

        if stump.len() >= start + length - 1 {
            return stump[(start - 1)..(start + length - 1)].to_string();
        }

        index += 1;
    }
}

pub fn run(lines: &[&str]) {
    let seed = lines[0].strip_prefix("Seed: ").unwrap();
    let start = lines[1].strip_prefix("Password start: ").unwrap().parse::<usize>().unwrap();
    let length = lines[2].strip_prefix("Password length: ").unwrap().parse::<usize>().unwrap();

    let pw = generate_password(seed, start, length);
    println!("Password: {pw}");
}
