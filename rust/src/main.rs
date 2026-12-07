#![allow(unused)]
use std::{fs::{self, File}, ops::Mul};

struct Matrix<T> {
    data: Vec<T>,
    shape: Vec<usize>
}

impl<T> Matrix<T> {
    fn new() -> Self {
        Self {
            data: Vec::new(),
            shape: Vec::new()
        }
    }
}

impl<T> Mul for Matrix<T> {
    type Output = Matrix<T>;
    fn mul(self, rhs: Self) -> Self::Output {
        let mut matrix = Matrix::new();
        matrix    
    }
}


struct States {
    cloudy: Vec<char>,
    sunny: Vec<char>,
    rainy: Vec<char>
}

impl States {
    fn new() -> Self {
        Self {
            cloudy: Vec::new(),
            sunny: Vec::new(),
            rainy: Vec::new()
        }
    }
    
}


fn main() {
    let states = fs::read_to_string("../data/weather_counts.txt").expect("File not found!!");
    

    println!("Hello, world!");
}
