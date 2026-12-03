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
        use std::collections::HashSet;

        let mut trees = HashSet::new();

        for (r, row) in self.rows.iter().enumerate() {
            for (c, cell) in row.0.iter().enumerate() {
                if cell.is_tree() {
                    trees.insert((r as isize, c as isize));
                }
            }
        }

        let mut result = 0;

        let points: Vec<_> = trees.iter().copied().collect();

        for &(r1, c1) in &points {
            for &(r2, c2) in &points {
                if (r1, c1) == (r2, c2) {
                    continue;
                }

                let dr = r2 - r1;
                let dc = c2 - c1;

                // Rotate 90 degrees.
                for (rr, cc) in [(-dc, dr), (dc, -dr)] {
                    let p3 = (r1 + rr, c1 + cc);
                    let p4 = (r2 + rr, c2 + cc);

                    if trees.contains(&p3) && trees.contains(&p4) {
                        result += 1;
                    }
                }
            }
        }

        result / 8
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
