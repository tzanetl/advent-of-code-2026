#[derive(Debug)]
struct Forest {
    width: usize,
    height: usize,
    trees: Vec<bool>,
}

impl Forest {
    fn index(&self, row: usize, col: usize) -> usize {
        self.width * row + col
    }

    #[cfg(debug_assertions)]
    fn pprint(&self) {
        println!("Forest\n");
        let mut row_buffer = String::with_capacity(self.width);
        for row in 0..self.height {
            let start = self.index(row, 0);
            let end = self.index(row, self.width - 1);
            row_buffer.extend(self.trees[start..=end].iter().map(|b| if *b { '#' } else { '.' }));
            println!("{}", row_buffer);
            row_buffer.clear();
        }
        println!("\nWidth:  {}\nHeight: {}", self.width, self.height);
    }

    fn new(first_row: &str) -> Self {
        let trees: Vec<_> = first_row.chars().map(|c| c == '#').collect();
        Self { width: trees.len(), height: 1, trees: trees }
    }

    fn grow(&mut self, row: &str) {
        let trees = row.chars().map(|c| c == '#');
        self.height += 1;
        self.trees.extend(trees);
    }

    fn is_tree(&self, row: usize, col: usize) -> Option<bool> {
        let index = self.index(row, col);
        self.trees.get(index).copied()
    }

    fn grow_until(first_row: &str, iter: &mut std::slice::Iter<'_, &str>) -> Self {
        let mut forest = Self::new(first_row);

        for row in iter {
            if row.is_empty() {
                break;
            }
            forest.grow(row);
        }
        forest
    }

    fn analyze_row(&self, row: usize) -> usize {
        let mut squares = 0;
        let mut corners: Vec<usize> = vec![];

        for col in 0..self.width {
            if !self.is_tree(row, col).unwrap() {
                continue;
            }
            for corner in &corners {
                let side_length = col - corner;
                let bottom_row = row + side_length;
                if self.is_tree(bottom_row, *corner).unwrap_or(false)
                    && self.is_tree(bottom_row, col).unwrap_or(false)
                {
                    squares += 1;
                }
            }
            corners.push(col);
        }

        return squares;
    }

    fn count_squares(&self) -> usize {
        let mut squares = 0;
        for row in 0..self.height {
            squares += self.analyze_row(row);
        }

        return squares;
    }
}

pub fn run(lines: &[&str]) {
    let mut iter = lines.iter();
    loop {
        let Some(first_row) = iter.next() else { break };
        let forest = Forest::grow_until(first_row, &mut iter);
        #[cfg(debug_assertions)]
        {
            forest.pprint();
        }
        let squares = forest.count_squares();
        println!("Squares in forest: {}", squares);
        println!();
    }
}
