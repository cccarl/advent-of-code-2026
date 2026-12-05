//https://adventofcode.com/2026/day/3
use std::{
    collections::HashSet,
    fs::File,
    io::{BufReader, Read},
};

#[derive(Hash, Eq, PartialEq, Debug)]
struct TreeCoord {
    x: usize,
    y: usize,
}

pub fn day3(input_num: u32) {
    let raw_input = match parsed(input_num) {
        Ok(contents) => contents,
        Err(e) => {
            eprintln!("Error: {}", e);
            return;
        }
    };

    let field_w = raw_input.lines().next().map_or(0, |l| l.len());
    let field_h = raw_input.lines().count();

    let mut tree_map: HashSet<TreeCoord> = HashSet::new();
    for (y, line) in raw_input.lines().enumerate() {
        for (x, char) in line.chars().enumerate() {
            if char == '#' {
                tree_map.insert(TreeCoord { x, y });
            }
        }
    }

    let mut final_tree_count = 0;
    for cursor_y in 0..(field_h - 1) {
        for cursor_x in 0..(field_w - 1) {
            let tree_found = tree_map.get(&TreeCoord {
                x: cursor_x,
                y: cursor_y,
            });

            match tree_found {
                Some(sqr_upleft) => {
                    let space_left = if field_h - cursor_y > field_w - cursor_x {
                        field_w - cursor_x
                    } else {
                        field_h - cursor_y
                    };
                    for side_size in 1..=space_left {
                        // up right
                        if let None = tree_map.get(&TreeCoord {
                            x: sqr_upleft.x,
                            y: sqr_upleft.y + side_size,
                        }) {
                            continue;
                        }
                        // down left
                        if let None = tree_map.get(&TreeCoord {
                            x: sqr_upleft.x + side_size,
                            y: sqr_upleft.y,
                        }) {
                            continue;
                        }
                        // down right
                        if let None = tree_map.get(&TreeCoord {
                            x: sqr_upleft.x + side_size,
                            y: sqr_upleft.y + side_size,
                        }) {
                            continue;
                        }
                        //println!("Tree found: {:?}, side size: {}", sqr_upleft, side_size);
                        final_tree_count += 1;
                    }
                }
                None => continue,
            }
        }
    }

    println!("[part 1] Final tree count: {}", final_tree_count);

    // part 2: rotated trees count!!
    let mut final_tree_count = 0;
    for cursor_y in 0..(field_h - 1) {
        for cursor_x in 0..(field_w - 1) {
            let tree_found = tree_map.get(&TreeCoord {
                x: cursor_x,
                y: cursor_y,
            });

            match tree_found {
                Some(sqr_upleft) => {
                    let biggest_square = if field_h > field_w { field_h } else { field_w };
                    for side_size in 1..=biggest_square {
                        for rotation in 0..side_size {
                            // up right check
                            let x_res = (sqr_upleft.x + side_size).checked_sub(rotation);
                            let x = if let Some(x) = x_res { x } else { continue };
                            let up_right = TreeCoord {
                                x,
                                y: sqr_upleft.y + rotation,
                            };
                            if let None = tree_map.get(&up_right) {
                                continue;
                            }

                            // down right check
                            let x_res = up_right.x.checked_sub(rotation);
                            let x = if let Some(x) = x_res { x } else { continue };
                            let y_res = (up_right.y + side_size).checked_sub(rotation);
                            let y = if let Some(y) = y_res { y } else { continue };
                            let down_right = TreeCoord { x, y };
                            if let None = tree_map.get(&down_right) {
                                continue;
                            }

                            // down left check
                            let x_res = (down_right.x + rotation).checked_sub(side_size);
                            let x = if let Some(x) = x_res { x } else { continue };
                            let y_res = down_right.y.checked_sub(rotation);
                            let y = if let Some(y) = y_res { y } else { continue };
                            let down_left = TreeCoord { x, y };
                            if let None = tree_map.get(&down_left) {
                                continue;
                            }
                            // println!(
                            //     "Tree found: {:?}, side: {}, rotation: {}",
                            //     sqr_upleft, side_size, rotation
                            // );
                            final_tree_count += 1;
                        }
                    }
                }
                None => continue,
            }
        }
    }
    println!("[part 2] Final tree count: {}", final_tree_count);
}

fn parsed(input_num: u32) -> std::io::Result<String> {
    let file = File::open(format!("inputs/{input_num}"))?;
    let mut buf_reader = BufReader::new(file);
    let mut contents = String::new();
    buf_reader.read_to_string(&mut contents)?;
    Ok(contents)
}
