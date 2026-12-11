#![allow(unused)]
use std::{
    fmt::{self, Display},
    fs,
    ops::Mul,
};

const MAX_DISPLAY_ROWS: usize = 8;
const MAX_DISPLAY_COLS: usize = 8;

#[derive(Debug, Clone)]
struct Matrix {
    rows: usize,
    cols: usize,
    data: Vec<f64>,
}

#[derive(Debug, Default)]
enum MatrixError {
    DimensionMismatch(String),
    InvalidData(String),
    #[default]
    None,
}

impl fmt::Display for MatrixError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MatrixError::DimensionMismatch(e) => write!(f, "{e}"),
            MatrixError::InvalidData(e) => write!(f, "{e}"),
            MatrixError::None => write!(f, "No errors found!")
        }
    }
}

impl Matrix {
    fn new() -> Self {
        Self {
            rows: 0,
            cols: 0,
            data: Vec::new(),
        }
    }

    fn from_data(rows: usize, cols: usize, data: Vec<f64>) -> Result<Self, MatrixError> {
        if data.len() != rows * cols {
            return Err(MatrixError::InvalidData(format!(
                "expected {} elements, got {}",
                rows * cols,
                data.len()
            )));
        }
        Ok(Self { rows, cols, data })
    }
}

/// Which indices to show along one axis. `None` marks the elided gap.
/// For n=20, max=8 -> [0,1,2,3, gap, 16,17,18,19]
fn visible_indices(n: usize, max: usize) -> Vec<Option<usize>> {
    if n <= max {
        (0..n).map(Some).collect()
    } else {
        let head = max / 2;
        let tail = max - head;
        (0..head)
            .map(Some)
            .chain(std::iter::once(None))
            .chain((n - tail..n).map(Some))
            .collect()
    }
}

impl fmt::Display for Matrix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.rows == 0 || self.cols == 0 {
            return write!(f, "[] ({}x{})", self.rows, self.cols);
        }

        let precision = f.precision(); // supports {:.2}
        let rows = visible_indices(self.rows, MAX_DISPLAY_ROWS);
        let cols = visible_indices(self.cols, MAX_DISPLAY_COLS);

        let format_cell = |r: usize, c: usize| -> String {
            let v = self.data[r * self.cols + c];
            match precision {
                Some(p) => format!("{:.*}", p, v),
                None => format!("{}", v),
            }
        };

        // Only the visible cells are ever formatted, so cost is O(MAX_ROWS * MAX_COLS).
        let grid: Vec<Vec<String>> = rows
            .iter()
            .map(|r| {
                cols.iter()
                    .map(|c| match (r, c) {
                        (Some(r), Some(c)) => format_cell(*r, *c),
                        (Some(_), None) => "…".to_string(),
                        (None, Some(_)) => "⋮".to_string(),
                        (None, None) => "⋱".to_string(),
                    })
                    .collect()
            })
            .collect();

        // Right-align each column to its widest entry.
        let widths: Vec<usize> = (0..cols.len())
            .map(|j| {
                grid.iter()
                    .map(|row| row[j].chars().count())
                    .max()
                    .unwrap_or(0)
            })
            .collect();

        for (i, row) in grid.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }
            write!(f, "| ")?;
            for (j, cell) in row.iter().enumerate() {
                if j > 0 {
                    write!(f, "  ")?;
                }
                write!(f, "{:>w$}", cell, w = widths[j])?;
            }
            write!(f, " |")?;
        }

        if self.rows > MAX_DISPLAY_ROWS || self.cols > MAX_DISPLAY_COLS {
            write!(f, "\n({}x{} matrix, truncated)", self.rows, self.cols)?;
        }
        Ok(())
    }
}

impl Mul for &Matrix {
    type Output = Result<Matrix, MatrixError>;

    // mental model, each row of lhs is multiplied by every column in rhs
    /*
     *  so |a  b|    |e  f|
     *     |    | x  |    |
     *     |c  d|    |g  h|
     *
     *   becomes:
     *    | a * e + b * g      a * f + b * h |
     *    | c * e + d * g      c * f + d * h |
     *
     */
    fn mul(self, rhs: Self) -> Self::Output {
        // since we already know the dimensions of our input matrices, we can precreate our matrix
        // with the Output dimensions already.
        // resulting matrix has size rows of first x columnx of the second.

        // do sanity checks.
        if self.cols != rhs.rows {
            return Err(MatrixError::DimensionMismatch(format!(
                "lhs is {}x{}, rhs is {}x{}: lhs cols must equal rhs rows",
                self.rows, self.cols, rhs.rows, rhs.cols
            )));
        }

        let mut data = Vec::with_capacity(self.rows * rhs.cols);

        for i in 0..self.rows {
            let row = &self.data[i * self.cols..(i + 1) * self.cols];
            for j in 0..rhs.cols {
                let col = rhs.data.iter().skip(j).step_by(rhs.cols);
                let dot: f64 = row.iter().zip(col).map(|(a, b)| a * b).sum();
                data.push(dot);
            }
        }

        Matrix::from_data(self.rows, rhs.cols, data)
    }
}

struct States {
    cloudy: Vec<char>,
    sunny: Vec<char>,
    rainy: Vec<char>,
    counts: [usize; 3],
    sequences: [[i32; 3]; 3],
    total: usize,
}

impl States {
    fn new() -> Self {
        Self {
            cloudy: Vec::new(),
            sunny: Vec::new(),
            rainy: Vec::new(),
            counts: [0; 3],
            sequences: [[0; 3]; 3],
            total: 0,
        }
    }

    // TODO: find a way of making the states generic i.e supports n states no 3 as hardcoded.
    fn base_probabilities(&self) -> Matrix {
        let mut base_probabilities = Matrix::new();
        base_probabilities.rows = 1;
        base_probabilities.cols = 3;
        
        let mut sum = self.counts.iter().sum::<usize>();
        for count in self.counts {
            base_probabilities.data.push(count as f64 / sum as f64);
        }

        assert!(base_probabilities.data.iter().sum::<f64>() == 1.0, "Base probabilities dont add up to 1");

        base_probabilities
    }

    fn parse_states(&mut self, source: String) {
        let mut sequences = [[0; 3]; 3];
        let mut previous: Option<usize> = None;

        for char in source.chars() {
            let current = match char.to_ascii_uppercase() {
                'C' => {
                    self.cloudy.push(char);
                    0
                }
                'S' => {
                    self.sunny.push(char);
                    1
                }
                'R' => {
                    self.rainy.push(char);
                    2
                }
                // Ignore anything that is not a weather state, and don't
                // count a transition across it.
                _ => {
                    previous = None;
                    continue;
                }
            };

            if let Some(previous) = previous {
                sequences[previous][current] += 1;
            }
            previous = Some(current);
        }

        self.total = self.cloudy.len() + self.sunny.len() + self.rainy.len();
        self.counts = [self.cloudy.len(), self.sunny.len(), self.rainy.len()];
        self.sequences = sequences;
    }

    fn calculate_probabilities(&self) -> Matrix {
        let mut row_sums = [0; 3];
        let mut matrix = Matrix::new();
        matrix.rows = self.sequences.len();
        matrix.cols = self.sequences[0].len();

        for (index, row) in self.sequences.iter().enumerate() {
            row_sums[index] = row.iter().sum();
        }

        for (counter, array) in self.sequences.iter().enumerate() {
            let divisor = row_sums[counter] as f64;
            // A state with no recorded outgoing transitions keeps a zero row
            // instead of panicking.
            array.iter().for_each(|x| {
                matrix.data.push(if divisor == 0.0 {
                    0.0
                } else {
                    *x as f64 / divisor
                });
            });
        }

        matrix
    }

    fn flatten(&self) -> Matrix {
        let mut matrix = Matrix::new();
        matrix.rows = self.sequences.len();
        matrix.cols = self.sequences[0].len();
        for array in self.sequences {
            array.iter().for_each(|x| matrix.data.push(*x as f64));
        }
        matrix
    }
}

impl Display for States {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "States counts ==> cloudy : {}, sunny : {}, rainy : {} ",
            self.cloudy.len(),
            self.sunny.len(),
            self.rainy.len()
        )
    }
}

fn main() {
    let states_source = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../data/weather_sequence.txt"
    ))
    .expect("File not found!!");

    let mut states = States::new();
    states.parse_states(states_source);
    let state_probs_matrix = states.calculate_probabilities();

    println!("{}", states);

    println!("Printing flattenned states...\n");
    println!("{}", states.flatten());
    println!("Printing state probabilities matrix....\n");
    println!("{}", state_probs_matrix);
    
    // TODO: do progressive matrix mulitplication to find base probabilities.
    // 
    // initialize a random state. [1,0,0]
    let start_state = match Matrix::from_data(1, 3, vec![1.0, 0.0, 0.0]) {
        Ok(matrix) => matrix,
        Err(e) => {
            std::process::exit(1);
        }
    };
    let max_iterations = 10000;
    let mut dist = start_state;
    let tol = 1e-12;
    let mut converged_at: Option<i32> = None;
    
    for i in 0..=max_iterations {
        let next = match (&dist * &state_probs_matrix) {
            Ok(matrix) => matrix,
            Err(e) => {
                println!("Matrix mulitplication failed with {e}!!");
                std::process::exit(1);
            }
        };

        let done = dist.data.iter().zip(&next.data).all(|(a, b)| (a -b).abs() <= tol);
        dist = next;

        if done {
            converged_at = Some(i);
            break;
        }
    }

    match converged_at {
        Some(i) => println!("Converged at {i} iterations: \n {dist}"),
        None => println!("NO convergence after {max_iterations} iterations!! last: \n{dist}")
    }
}
