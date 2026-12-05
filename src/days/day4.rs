//https://adventofcode.com/2026/day/4
use std::{
    fs::File,
    io::{BufReader, Read},
};

pub fn day4(input_num: u32) {
    let raw_input = match parsed(input_num) {
        Ok(contents) => contents,
        Err(e) => {
            eprintln!("Error: {}", e);
            return;
        }
    };

    let mut final_len_counter = 0;
    for line in raw_input.lines() {
        //println!("bar code: {}", line);

        let instruction_len = line.len();

        let mut shortest_seq_len = 1;
        let mut shortest_seq = vec![];
        let mut seq_found = false;
        while shortest_seq_len < instruction_len && !seq_found {
            // x will represent a replaceable character
            shortest_seq = vec!['x'; shortest_seq_len];
            while !seq_found {
                let mut last_idx_checked = 0;
                for (idx, char) in line.chars().enumerate() {
                    //println!("char: {char}, idx: {idx}, shortest_seq: {:?}", shortest_seq);
                    match &char {
                        'r' | 'o' | 'y' | 'g' | 'b' | 'v' => {
                            // replace x with the char found and restart line
                            if shortest_seq[idx % shortest_seq_len] == 'x' {
                                shortest_seq[idx % shortest_seq_len] = char;
                                break;
                            } else if shortest_seq[idx % shortest_seq_len] != char {
                                // not x! can't be replaced so this length is already screwed, move on to next one
                                shortest_seq_len += 1;
                                shortest_seq = vec!['x'; shortest_seq_len];
                                break;
                            }
                        }
                        '?' => {}
                        _ => {
                            println!("Unexpected char but still advancing: {}", char);
                        }
                    }
                    last_idx_checked += 1;
                }

                if last_idx_checked == instruction_len {
                    seq_found = true;
                }
            }
        }

        println!(
            "Bar Code: {}\t-\tShortest sequence: {:?}",
            line, shortest_seq
        );
        final_len_counter += shortest_seq.len();
    }

    println!("[part 1] Final length counter: {}", final_len_counter);

    // PART 2 ok i just copy pasted and replaced the main string, without a lines loop, boom it worked
    let mut final_len_counter = 0;
    let raw_input_single_line = raw_input.replace("\n", "");

    let instruction_len = raw_input_single_line.len();

    let mut shortest_seq_len = 1;
    let mut shortest_seq = vec![];
    let mut seq_found = false;
    while shortest_seq_len < instruction_len && !seq_found {
        // x will represent a replaceable character
        shortest_seq = vec!['x'; shortest_seq_len];
        while !seq_found {
            let mut last_idx_checked = 0;
            for (idx, char) in raw_input_single_line.chars().enumerate() {
                //println!("char: {char}, idx: {idx}, shortest_seq: {:?}", shortest_seq);
                match &char {
                    'r' | 'o' | 'y' | 'g' | 'b' | 'v' => {
                        // replace x with the char found and restart line
                        if shortest_seq[idx % shortest_seq_len] == 'x' {
                            shortest_seq[idx % shortest_seq_len] = char;
                            break;
                        } else if shortest_seq[idx % shortest_seq_len] != char {
                            // not x! can't be replaced so this length is already screwed, move on to next one
                            shortest_seq_len += 1;
                            shortest_seq = vec!['x'; shortest_seq_len];
                            break;
                        }
                    }
                    '?' => {}
                    _ => {
                        println!("Unexpected char but still advancing: {}", char);
                    }
                }
                last_idx_checked += 1;
            }

            if last_idx_checked == instruction_len {
                seq_found = true;
            }
        }
        final_len_counter += shortest_seq.len();
    }

    println!("[part 2] Final length counter: {}", final_len_counter);
}

fn parsed(input_num: u32) -> std::io::Result<String> {
    let file = File::open(format!("inputs/{input_num}"))?;
    let mut buf_reader = BufReader::new(file);
    let mut contents = String::new();
    buf_reader.read_to_string(&mut contents)?;
    Ok(contents)
}
