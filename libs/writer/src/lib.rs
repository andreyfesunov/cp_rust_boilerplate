use std::io::{BufWriter, Write};

pub fn writer_to_file(file_name: &str) -> BufWriter<Box<dyn Write>> {
    let file_obj = std::fs::File::create(file_name);
    let file = match file_obj {
        Ok(file) => file,
        Err(err) => panic!("Error while opening the file : {}", err),
    };
    BufWriter::new(Box::new(file))
}

pub fn writer_to_stdout() -> BufWriter<Box<dyn Write>> {
    BufWriter::new(Box::new(std::io::stdout()))
}
