mod printer;
mod scanner;

use crate::printer::Printer;
use scanner::Scanner;
use std::io::{BufReader, BufWriter, Write, stdin, stdout};

fn main() {
    let buf_reader = BufReader::new(stdin());
    let mut scanner = Scanner::new(buf_reader);
    let mut buf_writer = BufWriter::new(stdout());
    let mut printer = Printer::new(&mut buf_writer);

    let n = scanner.scan::<usize>();
    let v = scanner.scan_vec::<i64>(n);

    writeln!(printer, "{}", v.iter().sum::<i64>()).expect("Failed write");
}
