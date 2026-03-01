use std::io::BufRead;
use std::str::FromStr;

pub struct Scanner<T: BufRead> {
    buffer: Vec<String>,
    reader: T
}

impl <T: BufRead>Scanner<T> {
    pub fn new(reader: T) -> Self {
        Scanner { buffer: vec![], reader }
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