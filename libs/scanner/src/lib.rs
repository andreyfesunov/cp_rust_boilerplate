use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::str::FromStr;

pub struct Scanner<T: BufRead> {
    buffer: Vec<String>,
    reader: T,
}

impl<T: BufRead> Scanner<T> {
    pub fn new(reader: T) -> Self {
        Scanner {
            buffer: vec![],
            reader,
        }
    }

    pub fn scan<S: FromStr>(&mut self) -> S {
        loop {
            if let Some(token) = self.buffer.pop() {
                return token.parse().ok().expect("Failed parse");
            }
            let mut input = String::new();
            self.reader.read_line(&mut input).expect("Failed read");
            self.buffer = input.split_whitespace().rev().map(String::from).collect();
        }
    }

    pub fn scan_vec<S: FromStr>(&mut self, n: usize) -> Vec<S> {
        (0..n).map(|_| self.scan()).collect()
    }
}

pub fn scanner_from_file(file_name: &str) -> Scanner<BufReader<Box<dyn Read>>> {
    let file_res = match File::open(file_name) {
        Ok(file) => file,
        Err(error) => panic!("Problem opening the data file {}: {:?}", file_name, error),
    };
    Scanner::new(BufReader::new(Box::new(file_res) as Box<dyn Read>))
}