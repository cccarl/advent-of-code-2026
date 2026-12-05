//https://adventofcode.com/2026/day/1
use std::{
    collections::HashMap,
    fs::File,
    io::{BufReader, Read},
};

pub fn day1(input_num: u32) {
    let raw_input = match parsed(input_num) {
        Ok(contents) => contents,
        Err(e) => {
            eprintln!("Error: {}", e);
            return;
        }
    };

    let mut counters: HashMap<u32, u32> = HashMap::new();
    for num_str in raw_input.lines() {
        let num_parse = num_str.parse::<u32>();
        let id = match num_parse {
            Ok(n) => n,
            Err(_) => continue,
        };

        let counter_found = counters.get(&id);
        match counter_found {
            Some(counter) => counters.insert(id, counter + 1),
            None => counters.insert(id, 1),
        };
    }
    let mut counters_in_sorted = vec![];
    for counter in counters {
        counters_in_sorted.push(counter);
    }
    counters_in_sorted.sort_by(|a, b| b.1.cmp(&a.1));
    //println!("{:?}", counters_in_sorted);
    let final_result = counters_in_sorted[0].0 * counters_in_sorted[1].0 * counters_in_sorted[2].0;
    println!("Result of part 1: {}", final_result);
    counters_in_sorted.reverse();
    let final_restult_2 =
        counters_in_sorted[0].0 * counters_in_sorted[1].0 * counters_in_sorted[2].0;
    println!("Result of part 2: {}", final_restult_2);
}

fn parsed(input_num: u32) -> std::io::Result<String> {
    let file = File::open(format!("inputs/{input_num}"))?;
    let mut buf_reader = BufReader::new(file);
    let mut contents = String::new();
    buf_reader.read_to_string(&mut contents)?;
    Ok(contents)
}
