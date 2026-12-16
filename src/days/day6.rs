//https://adventofcode.com/2026/day/6
use std::{
    collections::HashMap,
    fs::File,
    io::{BufReader, Read},
};

#[derive(Debug, Clone, Copy)]
struct GridSpot {
    id: u32,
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
    let potential_corner = connections_unsorted
        .iter()
        .find(|s| {
            return s.1.len() == 2;
        })
        .expect("WTF no corner in input...");

    let assigned_start = GridSpot {
        id: *potential_corner.0,
        assigned_x: 0,
        assigned_y: 0,
        connection_up: None,
        connection_right: Some(potential_corner.1[0]),
        connection_down: Some(potential_corner.1[1]),
        connection_left: None,
    };
    println!("start position chosen: {:?}", assigned_start);

    // build grid in vec of vecs
    let mut grid: Vec<Vec<GridSpot>> = vec![vec![assigned_start.clone()]]; // init only row 1
    // step 1: build row 1 only
    let mut left_spot = assigned_start;
    loop {
        let (new_id, new_spot_connections_unsorted_found) =
            if let Some(prev_right_spot) = left_spot.connection_right {
                (prev_right_spot, connections_unsorted.get(&prev_right_spot))
            } else {
                panic!("This should not happen!");
            };

        let new_spot_connections_unsorted =
            new_spot_connections_unsorted_found.expect("This spot should always exist!");

        if new_spot_connections_unsorted.len() == 2 {
            println!("Corner found!");

            let down_spot = new_spot_connections_unsorted
                .iter()
                .find(|spot| {
                    if **spot == left_spot.id {
                        return false;
                    }
                    true
                })
                .expect("down spot not found: This spot should always exist!");

            let new_spot = GridSpot {
                id: new_id,
                assigned_x: left_spot.assigned_x + 1,
                assigned_y: 0,
                connection_up: None,
                connection_right: None,
                connection_down: Some(*down_spot),
                connection_left: Some(left_spot.id),
            };
            println!("Next spot selected: {:?}", new_spot);

            grid[0].push(new_spot);

            println!("We are done with row 1!");
            break;
        }

        let right_spot = new_spot_connections_unsorted
            .iter()
            .find(|spot| {
                if **spot == left_spot.id {
                    return false;
                }
                let connects = connections_unsorted
                    .get(spot)
                    .expect("SHould have been found hmm");
                if connects.len() == 3 || connects.len() == 2 {
                    return true;
                }
                false
            })
            .expect("right spot not found: This spot should always exist!");
        let down_spot = new_spot_connections_unsorted
            .iter()
            .find(|spot| {
                if **spot == left_spot.id {
                    return false;
                }
                let connects = connections_unsorted
                    .get(spot)
                    .expect("SHould have been found hmm");
                if connects.len() == 4 {
                    return true;
                }
                false
            })
            .expect("down spot not found: This spot should always exist!");

        let new_spot = GridSpot {
            id: new_id,
            assigned_x: left_spot.assigned_x + 1,
            assigned_y: 0,
            connection_up: None,
            connection_right: Some(*right_spot),
            connection_down: Some(*down_spot),
            connection_left: Some(left_spot.id),
        };
        //println!("Next spot selected: {:?}", new_spot);

        grid[0].push(new_spot);

        left_spot = new_spot;
    }

    println!("\nFirst row result:");
    for row in &grid {
        for spot in row {
            print!("{:?}", spot.id);
        }
    }
    println!();

    // step 2: build column 1
    let mut up_spot = assigned_start;
    loop {
        let (new_id, new_spot_connections_unsorted_found) =
            if let Some(prev_up_spot) = up_spot.connection_down {
                (prev_up_spot, connections_unsorted.get(&prev_up_spot))
            } else {
                panic!("This should not happen!");
            };

        let new_spot_connections_unsorted =
            new_spot_connections_unsorted_found.expect("This spot should always exist!");

        if new_spot_connections_unsorted.len() == 2 {
            println!("Corner found!");
            let right_spot = new_spot_connections_unsorted
                .iter()
                .find(|spot| {
                    if **spot == up_spot.id {
                        return false;
                    }
                    true
                })
                .expect("right spot not found: This spot should always exist!");

            let new_spot = GridSpot {
                id: new_id,
                assigned_x: 0,
                assigned_y: up_spot.assigned_y + 1,
                connection_up: Some(up_spot.id),
                connection_right: Some(*right_spot),
                connection_down: None,
                connection_left: None,
            };
            //println!("Next spot selected: {:?}", new_spot);

            grid.push(vec![new_spot]);

            //println!("We are done with col 1!");
            break;
        }

        let down_spot = new_spot_connections_unsorted
            .iter()
            .find(|spot| {
                if **spot == up_spot.id {
                    return false;
                }
                let connects = connections_unsorted
                    .get(spot)
                    .expect("Should have been found hmm");
                if connects.len() == 3 || connects.len() == 2 {
                    return true;
                }
                false
            })
            .expect("down spot not found: This spot should always exist!");
        let right_spot = new_spot_connections_unsorted
            .iter()
            .find(|spot| {
                if **spot == up_spot.id {
                    return false;
                }
                let connects = connections_unsorted
                    .get(spot)
                    .expect("SHould have been found hmm");
                if connects.len() == 4 {
                    return true;
                }
                false
            })
            .expect("down spot not found: This spot should always exist!");

        let new_spot = GridSpot {
            id: new_id,
            assigned_x: 0,
            assigned_y: up_spot.assigned_y + 1,
            connection_up: Some(up_spot.id),
            connection_right: Some(*right_spot),
            connection_down: Some(*down_spot),
            connection_left: None,
        };
        //println!("Next spot selected: {:?}", new_spot);

        grid.push(vec![new_spot.clone()]);

        up_spot = new_spot;
    }

    println!("\nFirst column result:");
    for col in &grid {
        print!("{:?}", col[0].id);
    }
    println!();

    // step 3: from row 2 build whole grid step by step
    let mut prev_row = grid[0].clone();
    for (row_idx, row) in grid.iter_mut().skip(1).enumerate() {
        let mut left_spot = row[0].clone();
        let mut col_idx = 1;
        loop {
            let new_id = left_spot
                .connection_right
                .expect("new spot should always exist");
            let new_unsorted_connections = connections_unsorted
                .get(&new_id)
                .expect("new spot should always exist");

            let conn_up = prev_row[col_idx].id;
            let conn_left = left_spot.id;

            // last row reached!!! makes things easier, just add right and down is None
            if new_unsorted_connections.len() == 3 && col_idx == 1 {
                //println!("LAST ROW START!");
                loop {
                    let new_id = left_spot
                        .connection_right
                        .expect("new spot should always exist");

                    let new_unsorted_connections = connections_unsorted
                        .get(&new_id)
                        .expect("new spot should always exist");

                    let conn_up = prev_row[col_idx].id;
                    let conn_left = left_spot.id;

                    if new_unsorted_connections.len() == 2 {
                        let new_spot_built = GridSpot {
                            id: new_id,
                            assigned_x: col_idx as u32,
                            assigned_y: row_idx as u32,
                            connection_up: Some(conn_up),
                            connection_right: None,
                            connection_down: None,
                            connection_left: Some(conn_left),
                        };
                        row.push(new_spot_built);
                        break;
                    }

                    let right_id = new_unsorted_connections.iter().find(|spt| {
                        if **spt == conn_up || **spt == conn_left {
                            return false;
                        }
                        true
                    });

                    let new_spot_built = GridSpot {
                        id: new_id,
                        assigned_x: col_idx as u32,
                        assigned_y: row_idx as u32,
                        connection_up: Some(conn_up),
                        connection_right: Some(*right_id.expect("right_id should always exist")),
                        connection_down: None,
                        connection_left: Some(conn_left),
                    };
                    row.push(new_spot_built);
                    col_idx += 1;
                    left_spot = new_spot_built;
                }
                break;
            }

            // last col
            if new_unsorted_connections.len() == 3 {
                //println!("end reached!");

                let down_id = new_unsorted_connections.iter().find(|spt| {
                    if **spt == conn_up || **spt == conn_left {
                        return false;
                    }
                    true
                });

                let new_spot_built = GridSpot {
                    id: new_id,
                    assigned_x: col_idx as u32,
                    assigned_y: row_idx as u32,
                    connection_up: Some(conn_up),
                    connection_right: None,
                    connection_down: Some(*down_id.expect("HELLO DID YOU FIND THIS")),
                    connection_left: Some(conn_left),
                };
                row.push(new_spot_built);

                break;
            }

            let mut right_spot_id = None;
            let mut down_spot_id = None;

            // find right by seeing what spot connects with up-right in the grid and is not already found up or left
            // find down by else above cond
            let up_right = prev_row[col_idx + 1];
            for connection_id in new_unsorted_connections {
                // skip id if it's up or left connection
                if *connection_id == prev_row[col_idx].id || *connection_id == left_spot.id {
                    continue;
                }

                let checking_conections = connections_unsorted
                    .get(connection_id)
                    .expect("WHY would this not exist");

                if checking_conections.contains(&up_right.id) {
                    right_spot_id = Some(*connection_id);
                } else {
                    down_spot_id = Some(*connection_id);
                }
            }

            let new_spot_built = GridSpot {
                id: new_id,
                assigned_x: col_idx as u32,
                assigned_y: row_idx as u32,
                connection_up: Some(prev_row[col_idx].id),
                connection_right: right_spot_id,
                connection_down: down_spot_id,
                connection_left: Some(left_spot.id),
            };

            row.push(new_spot_built);

            left_spot = new_spot_built;
            col_idx += 1;
        }
        prev_row = row.clone();
    }

    println!("\nFinal grid:");
    for row in &grid {
        for spot in row {
            print!("{}-", spot.id);
        }
        println!();
    }
    let len_row = grid[0].len();
    let len_col = grid.len();
    let middle_spot = grid[len_col / 2][len_row / 2];
    println!("\nMiddle spot ID: {}", middle_spot.id);
}

fn parsed(input_num: u32) -> std::io::Result<String> {
    let file = File::open(format!("inputs/{input_num}"))?;
    let mut buf_reader = BufReader::new(file);
    let mut contents = String::new();
    buf_reader.read_to_string(&mut contents)?;
    Ok(contents)
}
