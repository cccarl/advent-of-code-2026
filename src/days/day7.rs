//https://adventofcode.com/2026/day/7
use std::{
    collections::HashMap,
    fs::File,
    io::{BufReader, Read},
};

#[derive(Clone, Debug)]
enum Instruction {
    Position(i32, i32),
    RelativePosition(String, (i32, i32)),
    BetweenPositions(String, String),
}

pub fn day7(input_num: u32) {
    let raw_input = match parsed(input_num) {
        Ok(contents) => contents,
        Err(e) => {
            eprintln!("Error: {}", e);
            return;
        }
    };

    let mut instructions_collection: HashMap<String, Instruction> = HashMap::new();

    // parse input into hashmap
    for line in raw_input.lines() {
        let split = line.split(" ").collect::<Vec<&str>>();
        let item = split[0].to_string();
        if line.contains("is at") {
            let coords_raw = split[3].split(",").collect::<Vec<&str>>();
            let x = coords_raw[0]
                .parse::<i32>()
                .expect(&format!("Failed to get x in line: {}", line));
            let y = coords_raw[1]
                .parse::<i32>()
                .expect(&format!("Failed to get y in line: {}", line));
            instructions_collection.insert(item, Instruction::Position(x, y));
        } else if line.contains("between") {
            let item_pos_a = split[3].to_string();
            let item_pos_b = split[5].to_string();
            instructions_collection
                .insert(item, Instruction::BetweenPositions(item_pos_a, item_pos_b));
        } else if line.contains("is") {
            let item_from = split[4].to_string();
            let coords_raw = split[2].split(",").collect::<Vec<&str>>();
            let x = coords_raw[0]
                .parse::<i32>()
                .expect(&format!("Failed to get x in line: {}", line));
            let y = coords_raw[1]
                .parse::<i32>()
                .expect(&format!("Failed to get y in line: {}", line));
            instructions_collection.insert(item, Instruction::RelativePosition(item_from, (x, y)));
        } else {
            panic!("Case not covered found!");
        }
    }

    let shovel_inst = instructions_collection
        .get("SHOVEL")
        .expect("SHOVEL not in instructions...");

    let shovel_pos = get_position_of_item(&shovel_inst, &instructions_collection);

    println!("Shovel is at: {:?}", shovel_pos);
}

fn get_position_of_item(
    instruction: &Instruction,
    instructions_collection: &HashMap<String, Instruction>,
) -> (i32, i32) {
    //println!("{:?}", instruction);
    match instruction {
        Instruction::Position(x, y) => (*x, *y),
        Instruction::RelativePosition(item_from, (x_move, y_move)) => {
            let item_instr = instructions_collection
                .get(item_from)
                .expect("This should exist...");
            let pos_from = get_position_of_item(item_instr, instructions_collection);
            (pos_from.0 + x_move, pos_from.1 + y_move)
        }
        Instruction::BetweenPositions(item1, item2) => {
            let instr1 = instructions_collection
                .get(item1)
                .expect("This should exist...");
            let instr2 = instructions_collection
                .get(item2)
                .expect("This should exist...");
            let pos1 = get_position_of_item(instr1, instructions_collection);
            let pos2 = get_position_of_item(instr2, instructions_collection);

            ((pos1.0 + pos2.0) / 2, (pos1.1 + pos2.1) / 2)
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
