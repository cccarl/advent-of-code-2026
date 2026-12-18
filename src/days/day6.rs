//https://adventofcode.com/2026/day/6
use std::{
    collections::HashMap,
    fs::File,
    io::{BufReader, Read},
};

#[derive(Debug, Clone, Copy)]
struct GridSpot {
    id: i32,
    assigned_x: i32,
    assigned_y: i32,
    connection_up: Option<i32>,
    connection_right: Option<i32>,
    connection_down: Option<i32>,
    connection_left: Option<i32>,
}

pub fn day6(input_num: u32) {
    let raw_input = match parsed(input_num) {
        Ok(contents) => contents,
        Err(e) => {
            eprintln!("Error: {}", e);
            return;
        }
    };

    let mut connections_unsorted: HashMap<i32, Vec<i32>> = HashMap::new();
    // save all ids
    for line in raw_input.lines() {
        let node: Vec<&str> = line.split('-').collect();
        //println!("{:?}", node);
        let id = node[0].parse().unwrap();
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
        let id = node[0].parse().unwrap();
        let connections: Vec<&str> = node[1].split(',').collect();
        // save connections of main id
        {
            let connections_of_id = connections_unsorted.get_mut(&id).unwrap();
            for connection in &connections {
                let connection_id = connection.parse().unwrap();
                connections_of_id.push(connection_id);
            }
        }
        // save connections in reverse (conn -> id)
        {
            for connection in &connections {
                let connection_id: i32 = connection.parse().unwrap();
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
    println!("start position chosen in 0,0: {:?}", assigned_start);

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

            // ngl i just wanted to remove the warnings of these being unused
            println!("UP: {:?}", new_spot.connection_up);
            println!("DOWN: {:?}", new_spot.connection_down);
            println!("LEFT: {:?}", new_spot.connection_left);
            println!("RIGHT: {:?}", new_spot.connection_right);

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
                            assigned_x: col_idx as i32,
                            assigned_y: row_idx as i32,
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
                        assigned_x: col_idx as i32,
                        assigned_y: row_idx as i32,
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
                    assigned_x: col_idx as i32,
                    assigned_y: row_idx as i32,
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
                assigned_x: col_idx as i32,
                assigned_y: row_idx as i32,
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
    let mut id_1 = None;
    let mut id_2 = None;
    for row in &grid {
        for spot in row {
            print!("{}-", spot.id);
            if spot.id == 1 {
                id_1 = Some(spot);
            } else if spot.id == 2 {
                id_2 = Some(spot);
            }
        }
        println!();
    }
    let len_row = grid[0].len();
    let len_col = grid.len();
    let middle_spot = grid[len_col / 2][len_row / 2];
    println!("\nMiddle spot ID: {}", middle_spot.id);

    // part 2, ROTATE
    let spot_1 = id_1.expect("ID 1 not found!");
    let spot_2 = id_2.expect("ID 2 not found!");

    println!("\nID 1 spot: {:?}", spot_1);
    println!("ID 2 spot: {:?}", spot_2);

    let goal_coord_1 = (47, 30);
    let goal_coord_2 = (29, 59);
    // fun fact: only 2 spots are needed
    //let goal_coord_3 = (56, 35);

    let distance_1_2 = (
        spot_2.assigned_x as i32 - spot_1.assigned_x as i32,
        spot_2.assigned_y as i32 - spot_1.assigned_y as i32,
    );

    let goal_distance_1_2 = (
        goal_coord_2.0 as i32 - goal_coord_1.0 as i32,
        goal_coord_2.1 as i32 - goal_coord_1.1 as i32,
    );

    println!("Distance 1-2: {:?}", distance_1_2);
    println!("Goal distance 1-2: {:?}", goal_distance_1_2);
    let rotation_needed = check_needed_rotation(goal_distance_1_2, distance_1_2);
    println!("Rotation needed: {:?}", rotation_needed);

    for row in &mut grid {
        for mut spot in row {
            rotate_grid_spot(&mut spot, rotation_needed);
        }
    }

    // updated grid and first 3 ids
    println!("Rotated grid!!!");
    let mut id_1 = None;
    let mut id_2 = None;
    for row in &grid {
        for spot in row {
            //print!("{} ({},{})-", spot.id, spot.assigned_x, spot.assigned_y);
            if spot.id == 1 {
                id_1 = Some(spot.clone());
            } else if spot.id == 2 {
                id_2 = Some(spot.clone());
            }
        }
        //println!();
    }

    let spot_1 = id_1.expect("ID 1 not found!");
    let spot_2 = id_2.expect("ID 2 not found!");

    let traslation_to_apply = (
        goal_coord_1.0 - spot_1.assigned_x,
        goal_coord_1.1 - spot_1.assigned_y,
    );

    let mut spot_2026 = None;
    for row in &mut grid {
        for spot in row {
            spot.assigned_x += traslation_to_apply.0;
            spot.assigned_y += traslation_to_apply.1;
            if spot.id == 2026 {
                spot_2026 = Some((spot.assigned_x.clone(), spot.assigned_y.clone()));
            } else if spot.id == 1 {
                println!("\nID 1 spot rotated and translated: {:?}", spot);
            } else if spot.id == 2 {
                println!("ID 2 spot rotated and translated: {:?}", spot);
            }
        }
    }

    let distance_1_2 = (
        spot_2.assigned_x as i32 - spot_1.assigned_x as i32,
        spot_2.assigned_y as i32 - spot_1.assigned_y as i32,
    );

    println!("NEW Distance 1-2: {:?}", distance_1_2);

    println!("FINALLY: spot 2026 has the position: {:?}", spot_2026)
}

fn parsed(input_num: u32) -> std::io::Result<String> {
    let file = File::open(format!("inputs/{input_num}"))?;
    let mut buf_reader = BufReader::new(file);
    let mut contents = String::new();
    buf_reader.read_to_string(&mut contents)?;
    Ok(contents)
}

#[derive(Debug, Clone, Copy)]
enum Rotation {
    None,
    Rotate90,
    Rotate180,
    Rotate270,
    Mirror,
    MirrorRotation90,
    MirrorRotation180,
    MirrorRotation270,
}

// compare 2 vectors that start from origin and have the same length
fn check_needed_rotation((x1, y1): (i32, i32), (x2, y2): (i32, i32)) -> Rotation {
    match (x1, y1) {
        (x, y) if x == x2 && y == y2 => Rotation::None,
        (x, y) if x == y2 && y == -x2 => Rotation::Rotate90,
        (x, y) if x == -y2 && y == -x2 => Rotation::Rotate180,
        (x, y) if x == -y2 && y == x2 => Rotation::Rotate270,
        (x, y) if x == y2 && y == x2 => Rotation::Mirror,
        (x, y) if x == x2 && y == -y2 => Rotation::MirrorRotation90,
        (x, y) if x == -y2 && y == -x2 => Rotation::MirrorRotation180,
        (x, y) if x == -x2 && y == y2 => Rotation::MirrorRotation270,
        _ => panic!("Not the same length!"),
    }
}

fn rotate_grid_spot(spot: &mut GridSpot, rotation: Rotation) {
    let saved_x = spot.assigned_x;
    let saved_y = spot.assigned_y;
    match rotation {
        Rotation::None => {}
        Rotation::Rotate90 => {
            spot.assigned_x = saved_y;
            spot.assigned_y = -saved_x;
        }
        Rotation::Rotate180 => {
            spot.assigned_x = -saved_y;
            spot.assigned_y = -saved_x;
        }
        Rotation::Rotate270 => {
            spot.assigned_x = -saved_y;
            spot.assigned_y = saved_x;
        }
        Rotation::Mirror => {
            spot.assigned_x = saved_y;
            spot.assigned_y = saved_x;
        }
        Rotation::MirrorRotation90 => {
            spot.assigned_x = saved_x;
            spot.assigned_y = -saved_y;
        }
        Rotation::MirrorRotation180 => {
            spot.assigned_x = -saved_y;
            spot.assigned_y = -saved_x;
        }
        Rotation::MirrorRotation270 => {
            spot.assigned_x = -saved_x;
            spot.assigned_y = saved_y;
        }
    }
}
