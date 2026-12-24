use std::{
    collections::{HashSet, VecDeque},
    str::Chars,
};

fn join(values: &[u8]) -> usize {
    values.iter().fold(0, |acc, v| acc * 10 + (*v as usize))
}

fn separate(value: usize) -> Vec<u8> {
    if value == 0 {
        return vec![0; 1];
    }

    let digits = f64::log10(value as f64).floor() as usize + 1;
    let mut values: Vec<u8> = vec![0; digits];

    let mut quotient = value;
    for i in (0..digits).rev() {
        let digit = (quotient % 10) as u8;
        values[i] = digit;
        quotient = quotient / 10;
    }

    values
}

fn to_octal(value: usize) -> usize {
    let mut octal = 0;

    let mut index = 0;
    let mut quotient = value;

    while quotient > 0 {
        let digit = quotient % 8;
        octal += 10_usize.pow(index) * digit;
        quotient = quotient / 8;
        index += 1;
    }

    octal
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Operator {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Octal,
    Backspace,
}

#[derive(Debug)]
struct Scanner<'a> {
    source: Chars<'a>,
}

impl<'a> Scanner<'a> {
    fn new(source: &'a str) -> Self {
        Self { source: source.chars() }
    }

    fn consume(&mut self, expected: char) {
        let c = self.source.next().unwrap();
        if c == expected {
            return;
        }
        panic!("Expected {}, found {}", expected, c);
    }

    fn scan_number_token(&mut self, first: u8) -> Operator {
        if self.source.next().unwrap() == ']' {
            return Operator::Append(first);
        }
        self.consume('>');
        let second = self.source.next().unwrap().to_digit(10).unwrap() as u8;
        self.consume(']');
        Operator::Replace(first, second)
    }

    fn scan_next(&mut self) -> Option<Operator> {
        while let Some(token) = self.source.next() {
            match token {
                '[' | ' ' => continue,
                '0'..='9' => {
                    let first = token.to_digit(10).unwrap() as u8;
                    return Some(self.scan_number_token(first));
                }
                '*' => {
                    let digit = self.source.next().unwrap().to_digit(10).unwrap() as u8;
                    self.consume(']');
                    return Some(Operator::Multiply(digit));
                }
                '/' => {
                    let digit = self.source.next().unwrap().to_digit(10).unwrap() as u8;
                    self.consume(']');
                    return Some(Operator::Divide(digit));
                }
                'o' => {
                    self.consume('c');
                    self.consume('t');
                    self.consume(']');
                    return Some(Operator::Octal);
                }
                'b' => {
                    self.consume('k');
                    self.consume('s');
                    self.consume('p');
                    self.consume(']');
                    return Some(Operator::Backspace);
                }
                _ => {
                    dbg!(token);
                }
            }
        }

        None
    }
}

#[derive(Debug)]
struct Machine {
    digits: Vec<u8>,
    width: usize,
}

impl Machine {
    fn new(initial: usize, width: usize) -> Self {
        let new_digits = separate(initial);
        let mut new = Self { digits: vec![0], width };
        new.try_update(new_digits);
        new
    }

    fn try_update(&mut self, new_digits: Vec<u8>) {
        if new_digits.len() > self.width {
            return;
        }
        self.digits = new_digits;
    }

    fn as_usize(&self) -> usize {
        if self.digits.len() > self.width {
            panic!("Too many digits {:?}", self.digits);
        }

        join(&self.digits)
    }

    fn input(&mut self, operator: Operator) {
        match operator {
            Operator::Append(value) => {
                if self.digits.len() < self.width {
                    self.digits.push(value)
                }
            }
            Operator::Multiply(value) => {
                let number = self.as_usize();
                let result = number * value as usize;
                self.try_update(separate(result));
            }
            Operator::Divide(value) => {
                let number = self.as_usize();
                let result = number / value as usize;
                self.try_update(separate(result));
            }
            Operator::Replace(from, to) => {
                self.digits =
                    self.digits.iter().map(|d| if *d == from { to } else { *d }).collect();
            }
            Operator::Octal => {
                let number = self.as_usize();
                let result = to_octal(number);
                self.try_update(separate(result));
            }
            Operator::Backspace => {
                self.digits.pop();
                if self.digits.is_empty() {
                    self.digits.push(0);
                }
            }
        }
    }
}

fn combinations_of_three_operators(operators: &[Operator], initial: u8) -> HashSet<usize> {
    let mut numbers = HashSet::from([initial as usize]);

    for (first, second) in itertools::iproduct!(operators, operators) {
        let mut machine = Machine::new(initial as usize, usize::MAX);

        machine.input(*first);
        numbers.insert(machine.as_usize());

        machine.input(*second);
        numbers.insert(machine.as_usize());
    }

    numbers
}

fn sum_of_three_operator_combinations(line: &str) -> usize {
    let mut scanner = Scanner::new(line);
    let operators: Vec<Operator> = std::iter::from_fn(|| scanner.scan_next()).collect();

    let initial_values: Vec<u8> = operators
        .iter()
        .filter_map(|operator| match operator {
            Operator::Append(value) => Some(*value),
            Operator::Replace(initial, value) if initial == &0 => Some(*value),
            _ => None,
        })
        .collect();

    let numbers = initial_values.iter().fold(HashSet::new(), |mut acc, initial| {
        let new_numbers = combinations_of_three_operators(&operators, *initial);
        acc.extend(new_numbers);
        acc
    });
    numbers.into_iter().sum()
}

fn sum_of_four_digit_combinations(line: &str) -> usize {
    let mut scanner = Scanner::new(line);
    let operators: Vec<Operator> = std::iter::from_fn(|| scanner.scan_next()).collect();

    let mut queue: VecDeque<usize> = operators
        .iter()
        .filter_map(|operator| match operator {
            Operator::Append(value) => Some(*value as usize),
            Operator::Replace(initial, value) if initial == &0 => Some(*value as usize),
            _ => None,
        })
        .collect();

    let mut numbers: HashSet<usize> = HashSet::new();
    queue.iter().map(|value| numbers.insert(*value as usize)).last();

    while let Some(initial) = queue.pop_front() {
        for operator in &operators {
            let mut machine = Machine::new(initial, 4);
            machine.input(*operator);
            let value = machine.as_usize();
            if numbers.insert(value) {
                queue.push_back(value);
            }
        }
    }
    numbers.into_iter().sum()
}

pub fn run(lines: &[&str]) {
    let combination_sum: usize = sum_of_three_operator_combinations(lines[0]);
    println!("Sum of all three operator combinations: {combination_sum}");
    let four_digit_sum: usize = sum_of_four_digit_combinations(lines[0]);
    println!("Sum of all four digit numbers: {four_digit_sum}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_join() {
        let res = join(&[1, 2, 3]);
        assert_eq!(res, 123);
    }

    #[test]
    fn test_separate() {
        let res = separate(123);
        assert_eq!(res, vec![1, 2, 3]);
    }

    #[test]
    fn test_to_octal() {
        assert_eq!(to_octal(987), 1733);
    }
}
