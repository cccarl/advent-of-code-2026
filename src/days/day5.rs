//https://adventofcode.com/2026/day/5
use std::{
    fs::File,
    io::{BufReader, Read},
};

pub fn day5(input_num: u32) {
    let raw_input = match parsed(input_num) {
        Ok(contents) => contents,
        Err(e) => {
            eprintln!("Error: {}", e);
            return;
        }
    };
}

fn parsed(input_num: u32) -> std::io::Result<String> {
    let file = File::open(format!("inputs/{input_num}"))?;
    let mut buf_reader = BufReader::new(file);
    let mut contents = String::new();
    buf_reader.read_to_string(&mut contents)?;
    Ok(contents)
}
