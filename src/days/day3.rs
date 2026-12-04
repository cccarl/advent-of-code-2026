use std::{
    collections::HashSet,
    fs::File,
    io::{BufReader, Read},
};

#[derive(Hash, Eq, PartialEq)]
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
    for (x, line) in raw_input.lines().enumerate() {
        for (y, char) in line.chars().enumerate() {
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
                        final_tree_count += 1;
                    }
                }
                None => continue,
            }
        }
    }

    println!("Final tree count: {}", final_tree_count);
}

fn parsed(input_num: u32) -> std::io::Result<String> {
    let file = File::open(format!("inputs/{input_num}"))?;
    let mut buf_reader = BufReader::new(file);
    let mut contents = String::new();
    buf_reader.read_to_string(&mut contents)?;
    Ok(contents)
}
