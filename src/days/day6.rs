//https://adventofcode.com/2026/day/6
use std::{
    collections::HashMap,
    fs::File,
    io::{BufReader, Read},
};

#[derive(Debug)]
struct GridSpot {
    assigned_x: u32,
    assigned_y: u32,
    connection_up: Option<u32>,
    connection_right: Option<u32>,
    connection_down: Option<u32>,
    connection_left: Option<u32>,
}

pub fn day6(input_num: u32) {
    let raw_input = match parsed(input_num) {
        Ok(contents) => contents,
        Err(e) => {
            eprintln!("Error: {}", e);
            return;
        }
    };

    let mut connections_unsorted: HashMap<u32, Vec<u32>> = HashMap::new();
    // save all ids
    for line in raw_input.lines() {
        let node: Vec<&str> = line.split('-').collect();
        //println!("{:?}", node);
        let id: u32 = node[0].parse().unwrap();
        let connections: Vec<&str> = node[1].split(',').collect();
        connections_unsorted.insert(id, vec![]);
        for connection in connections {
            connections_unsorted.insert(connection.parse().unwrap(), vec![]);
        }
    }
    //println!("all ids: {:?}", connections_unsorted);
    // set all conenctions with each id
    for line in raw_input.lines() {
        let node: Vec<&str> = line.split('-').collect();
        let id: u32 = node[0].parse().unwrap();
        let connections: Vec<&str> = node[1].split(',').collect();
        // save connections of main id
        {
            let connections_of_id = connections_unsorted.get_mut(&id).unwrap();
            for connection in &connections {
                let connection_id: u32 = connection.parse().unwrap();
                connections_of_id.push(connection_id);
            }
        }
        // save connections in reverse (conn -> id)
        {
            for connection in &connections {
                let connection_id: u32 = connection.parse().unwrap();
                let connections_reverse = connections_unsorted.get_mut(&connection_id).unwrap();
                connections_reverse.push(id);
            }
        }
    }
    //println!("all ids with connections: {:?}", connections_unsorted);
    let potential_corner = connections_unsorted.iter().find(|s| {
        return s.1.len() == 2;
    });
    let assigned_start = match potential_corner {
        Some(s) => GridSpot {
            assigned_x: 0,
            assigned_y: 0,
            connection_up: None,
            connection_right: Some(s.1[0]),
            connection_down: Some(s.1[1]),
            connection_left: None,
        },
        None => {
            panic!("WTF no corner in input...");
        }
    };
    println!("start position chosen: {:?}", assigned_start);
}

fn parsed(input_num: u32) -> std::io::Result<String> {
    let file = File::open(format!("inputs/{input_num}"))?;
    let mut buf_reader = BufReader::new(file);
    let mut contents = String::new();
    buf_reader.read_to_string(&mut contents)?;
    Ok(contents)
}
