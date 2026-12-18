// rust solution for advent of code 2025 day 4

use std::fs;

fn accessable_number_off_rolls(mut map: Vec<Vec<bool>>) -> i32 {
    // add padding around the map to prevent "if spagetti" which would
    // otherwise be nesesarry in the loop to handle corners

    let n_rows = map.len();
    let n_cols = map[0].len();

    // add padding to the sides
    for i in 0..n_rows {
        map[i].insert(0, false);
        map[i].push(false);
    }

    // add padding to top and bottom
    let pad = vec![false; n_cols + 2];
    map.insert(0, pad.clone());
    map.push(pad);

    // loop over orignal map
    // origin of coordinate system in upper left. x pointing right. y pointing down
    let mut cnt_accessable = 0;

    for x in 1..n_rows + 1 {
        for y in 1..n_cols + 1 {
            if map[y][x] == true {
                let mut cnt_rolls = 0;

                let adjacent_positions: Vec<(usize, usize)> = vec![
                    (y - 1, x - 1),
                    (y - 1, x),
                    (y - 1, x + 1),
                    (y, x - 1),
                    (y, x + 1),
                    (y + 1, x - 1),
                    (y + 1, x),
                    (y + 1, x + 1),
                ];

                for adj_pos in adjacent_positions.into_iter() {
                    if map[adj_pos.0][adj_pos.1] == true {
                        cnt_rolls += 1;
                    }
                }

                if cnt_rolls < 4 {
                    cnt_accessable += 1;
                }
            }
        }
    }

    return cnt_accessable;
}

/// map the input to an array of bools (true for a paper roll and falls for a empty spot)
fn map_input_to_bool_array(input: Vec<String>) -> Vec<Vec<bool>> {
    let mut output = Vec::new();

    for line in input {
        let mut row = Vec::new();

        for elem in line.chars() {
            if elem == '@' {
                row.push(true);
            } else {
                row.push(false);
            }
        }
        output.push(row);
    }
    output
}

fn read_lines(file_path: &str) -> Vec<String> {
    let contents = fs::read_to_string(file_path).unwrap();
    contents.lines().map(|line| line.to_string()).collect()
}

fn main() {
    let file_path = "./input.txt";
    let lines = read_lines(file_path);

    for line in &lines {
        println!("{}", line);
    }

    let paper_roll_map = map_input_to_bool_array(lines);

    let accessable = accessable_number_off_rolls(paper_roll_map);

    println!("\nResult {}", accessable);
}
