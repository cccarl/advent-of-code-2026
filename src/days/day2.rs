//https://adventofcode.com/2026/day/2
use std::{
    fs::File,
    io::{BufReader, Read},
};

// enum Color {
//     RED = 0,
//     ORANGE = 1,
//     YELLOW = 2,
//     GREEN = 3,
//     BLUE = 4,
//     VIOLET = 5,
// }

const AMOUNT_OF_OPTIONS: i32 = 6; // hardcoding ftw

pub fn day2(input_num: u32) {
    let raw_input = match parsed(input_num) {
        Ok(contents) => contents,
        Err(e) => {
            eprintln!("Error: {}", e);
            return;
        }
    };

    // part 1
    let final_sum = part1_sum(&raw_input);
    println!("[Part 1] Final sum: {final_sum}");

    // part 2: rearrange to get the longest route possible
    let mut new_order = String::new();
    let mut value_to_find = AMOUNT_OF_OPTIONS;
    while value_to_find != 0 {
        for curr_char in raw_input.chars() {
            let value = if let Ok(val) = get_value_of_step(curr_char) {
                val
            } else {
                continue;
            };
            if value == value_to_find % AMOUNT_OF_OPTIONS {
                new_order.push(curr_char);
            }
        }
        value_to_find -= 1;
    }

    println!("New order: {:?}", new_order);

    let part2_long_journey_sum = part1_sum(&new_order);
    println!("[Part 2] Long journey sum: {part2_long_journey_sum}");
}

fn get_value_of_step(step: char) -> Result<i32, ()> {
    let val = match &step {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => return Err(()),
    };
    Ok(val)
}

fn part1_sum(input: &str) -> i32 {
    let mut old_step = 'r';
    let mut final_sum = 0;
    for new_step in input.chars() {
        let new_value_parse = get_value_of_step(new_step);
        if let Err(_) = new_value_parse {
            continue;
        }
        let new_value = new_value_parse.unwrap();
        let old_value = get_value_of_step(old_step).unwrap();

        if new_value > old_value {
            final_sum += new_value - old_value;
        } else {
            final_sum += AMOUNT_OF_OPTIONS - (old_value - new_value);
        }

        //println!("{}-{new_step} -> {final_sum}", old_step);
        old_step = new_step;
    }

    final_sum
}

fn parsed(input_num: u32) -> std::io::Result<String> {
    let file = File::open(format!("inputs/{input_num}"))?;
    let mut buf_reader = BufReader::new(file);
    let mut contents = String::new();
    buf_reader.read_to_string(&mut contents)?;
    Ok(contents)
}
