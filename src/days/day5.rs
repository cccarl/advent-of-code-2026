//https://adventofcode.com/2026/day/5
use std::{
    collections::HashSet,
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

    // part 1
    // qustion: what numbers can be reached by pressing 3 buttons at most?
    let mut all_reachable: HashSet<_> = HashSet::new();
    let buttons: Vec<&str> = raw_input.strip_suffix('\n').unwrap().split(' ').collect();
    let mut curr_display: u32 = 0;
    for i in 0..buttons.len() {
        for j in 0..buttons.len() {
            for k in 0..buttons.len() {
                // only start with buttons that set a number
                if &buttons[k][2..3] != "]" && &buttons[k][0..3] != "[0-" {
                    continue;
                }

                button_parser(buttons[k], &mut curr_display);
                all_reachable.insert(curr_display);
                button_parser(buttons[j], &mut curr_display);
                all_reachable.insert(curr_display);
                button_parser(buttons[i], &mut curr_display);
                all_reachable.insert(curr_display);
                // println!(
                //     "Pushed: {}\t ->\t{}\t->\t{}\tResult: {}",
                //     buttons[k], buttons[j], buttons[i], curr_display
                // );
                curr_display = 0;
            }
        }
    }

    let sum_of_values: u32 = all_reachable.iter().sum();
    println!(
        "[part 1] Sum of all values possible with 3 buttons: {}",
        sum_of_values
    );

    // part 2: infinite button pressed, but results can't be more than 4 digits

    // my approach: start with 0, press all buttons, and map resutlts
    // then iteratively do the same for all results
    // each branch will be cut off once all the results are more than 4 digits OR they are already in the results collection

    let mut all_possible_values: HashSet<_> = HashSet::from([0]);
    let mut values_to_check = HashSet::from([0]);
    let mut checked_values = HashSet::new();
    // create branches for each one in dephth till no more is possible
    loop {
        let val_to_check_opt = {
            let val_to_check_next = values_to_check.iter().next();
            match val_to_check_next {
                Some(val_to_check) => Some(*val_to_check),
                None => {
                    // start exiting after this
                    None
                }
            }
        };

        let val_to_check = match val_to_check_opt {
            Some(val) => val,
            // bye! we are done
            None => break,
        };

        values_to_check.remove(&val_to_check);
        checked_values.insert(val_to_check);
        let mut values_from_this_display = vec![];
        for inst in &buttons {
            let mut curr_display = val_to_check;
            button_parser(inst, &mut curr_display);
            values_from_this_display.push(curr_display);
            if curr_display > 9999 {
                continue;
            }
            if !checked_values.contains(&curr_display) {
                values_to_check.insert(curr_display);
                println!("New to check: {}", curr_display);
            }

            all_possible_values.insert(curr_display);
        }
        println!(
            "values from value {} -> {:?}\n",
            val_to_check, values_from_this_display
        );
    }

    let sum_of_values: u32 = all_possible_values.iter().sum();
    println!("[part 2] Sum of ALL reachable values: {}", sum_of_values);
}

/// Mutates the display value depending on the instruction given
///
/// [A]: append A to the number on display, if 0, replace
///
/// [*A]: multiply the number on display by N
///
/// [/A]: divide the number on display by A, only keep integer
///
/// [A->B]: any A on display becomes B
///
/// [oct]: replace display number with its octal representation
///
/// [bksp]: delete unit digit, single digits become 0
fn button_parser(instruction: &str, display_value: &mut u32) {
    let instruction_cleaned = instruction.replace('[', "").replace(']', "");
    match instruction_cleaned.as_ref() {
        instruction_cleaned if instruction_cleaned.len() == 1 => {
            let val_to_append: u32 = if let Ok(val) = instruction_cleaned.parse() {
                val
            } else {
                println!("Could not parse [A]: {instruction_cleaned}");
                return;
            };
            *display_value *= 10;
            *display_value += val_to_append;
        }
        instruction_cleaned if instruction_cleaned.contains('*') => {
            let instr_value: u32 = if let Ok(value) = instruction_cleaned.replace("*", "").parse() {
                value
            } else {
                println!("Could not parse [*A]: {instruction_cleaned}");
                return;
            };
            *display_value *= instr_value;
        }
        instruction_cleaned if instruction_cleaned.contains('/') => {
            let instr_value = if let Ok(value) = instruction_cleaned.replace("/", "").parse::<u32>()
            {
                value
            } else {
                println!(
                    "Could not parse [/A]: {}",
                    instruction_cleaned.replace("/", "")
                );
                return;
            };
            *display_value /= instr_value;
        }
        instruction_cleaned
            if instruction_cleaned.contains("->") && instruction_cleaned.len() == 4 =>
        {
            let instr_val_to_replace = &instruction_cleaned[0..1];
            let instr_val_to_put = &instruction_cleaned[3..4];
            let display_str = format!("{}", *display_value);
            let new_display = display_str.replace(instr_val_to_replace, instr_val_to_put);
            if let Ok(value) = new_display.parse() {
                *display_value = value;
            };
        }
        "oct" => {
            // add all values that will componse the new octal number
            let mut octal_val_to_add = 1;
            let mut octal_decomp_vals = vec![];
            while octal_val_to_add <= *display_value {
                octal_decomp_vals.push(octal_val_to_add);
                octal_val_to_add = octal_val_to_add * 8;
            }

            let mut octal_parsed = 0;
            let mut aux = *display_value;
            for decomp_val in octal_decomp_vals.into_iter().rev() {
                let remainder = aux % decomp_val;
                aux = aux / decomp_val;
                octal_parsed = octal_parsed * 10 + aux;
                // println!(
                //     "Octal decomp: {}, Aux: {}, Remainder: {}",
                //     decomp_val, aux, remainder
                // );
                aux = remainder;
            }
            *display_value = octal_parsed;
        }
        "bksp" => {
            *display_value /= 10;
        }
        _ => {
            println!("Unknown isntruction");
        }
    }
}

fn parsed(input_num: u32) -> std::io::Result<String> {
    let file = File::open(format!("inputs/{input_num}"))?;
    let mut buf_reader = BufReader::new(file);
    let mut contents = String::new();
    buf_reader.read_to_string(&mut contents)?;
    Ok(contents)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_button_parser() {
        let mut display = 2;
        button_parser("[*5]", &mut display);
        assert_eq!(display, 10);

        button_parser("[/2]", &mut display);
        assert_eq!(display, 5);

        button_parser("[*5]", &mut display);
        assert_eq!(display, 25);

        let mut display = 25;
        button_parser("[2->9]", &mut display);
        assert_eq!(display, 95);
    }

    #[test]
    fn test_octal_parser() {
        let mut display = 125;
        button_parser("[oct]", &mut display);
        assert_eq!(display, 175);

        let mut display = 88;
        button_parser("[oct]", &mut display);
        assert_eq!(display, 130);

        let mut display = 5;
        button_parser("[oct]", &mut display);
        assert_eq!(display, 5);

        let mut display = 670;
        button_parser("[oct]", &mut display);
        assert_eq!(display, 1236);

        let mut display = 55555;
        button_parser("[oct]", &mut display);
        assert_eq!(display, 154403);

        let mut display = 64;
        button_parser("[oct]", &mut display);
        assert_eq!(display, 100);
    }

    #[test]
    fn test_bksp_parser() {
        let mut display = 125;
        button_parser("[bksp]", &mut display);
        assert_eq!(display, 12);

        let mut display = 4;
        button_parser("[bksp]", &mut display);
        assert_eq!(display, 0);
    }
}
