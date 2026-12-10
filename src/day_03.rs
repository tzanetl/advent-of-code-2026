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

    fn analyse_row(&self, row: usize) -> usize {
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
            squares += self.analyse_row(row);
        }

        return squares;
    }

    fn check_rotated_corners(
        &self,
        row_right: usize,
        col_right: usize,
        right: usize,
        down: usize,
    ) -> bool {
        // Bottom corner
        let row_down = row_right + right;
        let col_down = if let Some(col) = col_right.checked_sub(down) {
            col
        } else {
            return false;
        };
        if !self.is_tree(row_down, col_down).unwrap_or(false) {
            return false;
        }

        // Left corner
        let row_left = row_down - down;
        let col_left = if let Some(col) = col_down.checked_sub(right) {
            col
        } else {
            return false;
        };
        self.is_tree(row_left, col_left).unwrap_or(false)
    }

    fn analyse_sector(&self, row_top: usize, col_top: usize) -> usize {
        let mut squares = 0;

        for col_right in (col_top + 1)..self.width {
            let range = self.height - row_top;
            // +1 not needed for end of range..I think
            for row_right in (row_top)..(row_top + range) {
                if !self.is_tree(row_right, col_right).unwrap_or(false) {
                    continue;
                }
                let right = col_right - col_top;
                let down = row_right - row_top;
                if self.check_rotated_corners(row_right, col_right, right, down) {
                    squares += 1;
                }
            }
        }

        return squares;
    }

    fn analyse_row_angled(&self, row: usize) -> usize {
        let mut squares = 0;

        let mut col: usize = 0;
        while col < self.width {
            if !self.is_tree(row, col).unwrap() {
                col += 1;
                continue;
            }
            squares += self.analyse_sector(row, col);
            col += 1;
        }

        return squares;
    }

    fn count_squares_angled(&self) -> usize {
        let mut squares = 0;

        for row in 0..self.height {
            squares += self.analyse_row_angled(row);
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
        let squares_angled = forest.count_squares_angled();
        println!("Squares in forest       : {}", squares);
        println!("Angled squares in forest: {}", squares_angled);
        println!();
    }
}
