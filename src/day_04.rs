fn check_pattern(barcode: &[char], size: usize, start: usize) -> bool {
    let mut pattern: Vec<char> = vec!['?'; size];

    // pos is the barcode index of the last color in the pattern
    for pos in (start..(barcode.len() + size - 1)).step_by(size) {
        for pattern_index in (0..size).rev() {
            let barcode_index = if let Some(index) = pos.checked_sub(size - pattern_index - 1) {
                index
            } else {
                break;
            };
            if barcode_index >= barcode.len() {
                continue;
            }

            if barcode[barcode_index] == '?' {
                continue;
            }
            if pattern[pattern_index] == '?' {
                pattern[pattern_index] = barcode[barcode_index];
                continue;
            }
            if pattern[pattern_index] != barcode[barcode_index] {
                return false;
            }
        }
    }
    true
}

fn shortest_pattern(line: &str) -> usize {
    let barcode: Vec<char> = line.chars().collect();
    for size in 1..line.len() {
        for start in 0..size {
            if check_pattern(&barcode, size, start) {
                return size;
            }
        }
    }
    line.len()
}

fn count_shortest(lines: &[&str]) -> usize {
    let mut count = 0;

    for line in lines {
        count += shortest_pattern(line);
    }

    count
}

pub fn run(lines: &[&str]) {
    let number_of_instructions = count_shortest(lines);
    println!("Number of instructions: {number_of_instructions}");
    let joined = lines.join("");
    let instructions_on_joined = shortest_pattern(&joined);
    println!("Number of instructions on a joined barcode: {instructions_on_joined}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let line = "rgbrgbrgbr";
        let res = shortest_pattern(line);
        assert_eq!(res, 3);
    }

    #[test]
    fn test_2() {
        let line = "?rv";
        let res = shortest_pattern(line);
        assert_eq!(res, 2);
    }

    #[test]
    fn test_3() {
        let line = "o??v???y";
        let res = shortest_pattern(line);
        assert_eq!(res, 5);
    }
}
