use std::ops::Index;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq)]
enum GridCell {
    Soil,
    Tree,
}

impl GridCell {
    fn is_tree(&self) -> bool {
        matches!(self, GridCell::Tree)
    }

    fn is_soil(&self) -> bool {
        matches!(self, GridCell::Soil)
    }
}

#[derive(Debug, Clone, Copy)]
struct Row([GridCell; 141]);

impl Index<usize> for Row {
    type Output = GridCell;

    fn index(&self, index: usize) -> &Self::Output {
        &self.0[index]
    }
}

impl IntoIterator for Row {
    type Item = GridCell;
    type IntoIter = std::array::IntoIter<GridCell, 141>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

#[derive(Debug)]
struct Grid {
    rows: Vec<Row>,
}

impl Grid {
    fn new(rows: Vec<Row>) -> Self {
        Self { rows }
    }
}

#[derive(Debug)]
enum GridParseError {
    InvalidCharacter(usize, usize),
    InvalidLineSize(usize),
}

impl FromStr for Grid {
    type Err = GridParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut rows = Vec::<Row>::new();
        for (pos_i, i) in s.lines().enumerate() {
            let mut cells = Vec::<GridCell>::new();
            for (pos_j, j) in i.chars().enumerate() {
                cells.push(match j {
                    '#' => {
                        if cfg!(debug_assertions) {
                            println!("Tree at ({}, {})", pos_i, pos_j);
                        }
                        GridCell::Tree
                    }
                    '.' => {
                        if cfg!(debug_assertions) {
                            println!("Soil at ({}, {})", pos_i, pos_j);
                        }
                        GridCell::Soil
                    }
                    _ => return Err(GridParseError::InvalidCharacter(pos_i, pos_j)),
                });
            }

            if cells.len() != 141 {
                return Err(GridParseError::InvalidLineSize(cells.len()));
            } else {
                rows.push(Row(cells.try_into().unwrap()));
            }
        }

        Ok(Grid::new(rows))
    }
}

impl Grid {
    fn find_squares(&self) -> usize {
        let mut result = 0usize;
        // Stores tree coordinates as (row, col)
        let mut tree_coordinates = Vec::<(usize, usize)>::new();
        let mut row_adjacent = Vec::<((usize, usize), (usize, usize))>::new();
        let mut col_adjacent = Vec::<((usize, usize), (usize, usize))>::new();

        // Figure out tree coordinates first
        for (pos_i, i) in self.rows.iter().enumerate() {
            for (pos_j, j) in i.into_iter().enumerate() {
                match j {
                    GridCell::Soil => continue,
                    GridCell::Tree => tree_coordinates.push((pos_i, pos_j)),
                }
            }
        }
        // Find adjacent trees in the same row and store them in row_adjacent
        tree_coordinates.iter().enumerate().for_each(|(pos_i, i)| {
            // Sort by row, then column so adjacent entries can be checked.
            let mut trees = tree_coordinates.clone();
            trees.sort_unstable();
            for pair in trees.windows(2) {
                let ((row_a, col_a), (row_b, col_b)) = (pair[0], pair[1]);
                if row_a == row_b && col_b == col_a + 1 {
                    if cfg!(debug_assertions) {
                        println!(
                            "Row adjacent: ({}, {}) -> ({}, {})",
                            row_a, col_a, row_b, col_b
                        );
                    }
                    row_adjacent.push((pair[0], pair[1]));
                }
            }
        });
        // Find adjacent trees in the same column and store them in col_adjacent
        // Sort by column, then row so adjacent entries can be checked.
        let mut trees = tree_coordinates.clone();
        trees.sort_unstable_by_key(|(row, col)| (*col, *row));
        for pair in trees.windows(2) {
            let ((row_a, col_a), (row_b, col_b)) = (pair[0], pair[1]);
            if col_a == col_b && row_b == row_a + 1 {
                if cfg!(debug_assertions) {
                    println!(
                        "Column adjacent: ({}, {}) -> ({}, {})",
                        row_a, col_a, row_b, col_b
                    );
                }
                col_adjacent.push((pair[0], pair[1]));
            }
        }

        // Cartesian product of tree_coordinates with itself
        let tree_pairs = itertools::iproduct!(tree_coordinates.iter(), tree_coordinates.iter())
            .map(|(i, j)| (i.clone(), j.clone())); // own (i, j)

        // If there exists a pair that is row adjacent
        // and if there exists another pair that is column adjacent to it
        // it's a square
        for &(r1, c1) in &trees {
            for &(r2, c2) in &trees {
                if r1 != r2 {
                    continue;
                }

                if c2 <= c1 {
                    continue;
                }

                let side = c2 - c1;
                let bottom = r1 + side;

                if bottom >= self.rows.len() {
                    continue;
                }

                if trees.contains(&(bottom, c1)) && trees.contains(&(bottom, c2)) {
                    println!(
                        "Square: ({r1}, {c1}), ({r1}, {c2}), ({bottom}, {c1}), ({bottom}, {c2})"
                    );

                    result += 1;
                }
            }
        }
        if cfg!(debug_assertions) {
            println!("Found {} squares", result);
        }
        result
    }
}
fn main() -> std::io::Result<()> {
    let forest_raw = std::fs::read_to_string("input")?;
    let forest = Grid::from_str(forest_raw.as_str()).unwrap();

    println!(
        "Number of squares in this forest is {}",
        forest.find_squares()
    );
    Ok(())
}
