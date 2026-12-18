// rust solution for advent of code 2025 day 2

use std::fs;

/// get the invalid ids of a range
fn get_invalid_ids_of_range(range: String) -> Vec<u64> {
    let mut invalid_ids: Vec<u64> = vec![];
    let (start_id, end_id) = range.split_once('-').unwrap();
    let start_id: u64 = start_id.parse().unwrap();
    let end_id: u64 = end_id.parse().unwrap();

    for id in start_id..=end_id {
        let id_as_str = id.to_string();
        let n_digits = id_as_str.len();

        if n_digits % 2 == 0 {
            let (first_half, second_half) = id_as_str.split_at(n_digits / 2);
            if first_half == second_half {
                invalid_ids.push(id);
            }
        }
    }

    invalid_ids
}

/// get the sum of all invalid ids
fn sum_of_all_invalid_ids(ranges: Vec<String>) -> u64 {
    let mut sum = 0;
    for range in ranges {
        let invalid_ids: Vec<u64> = get_invalid_ids_of_range(range);
        if !invalid_ids.is_empty() {
            for invalid_id in invalid_ids {
                sum += invalid_id;
            }
        }
    }
    sum
}

fn split_into_ranges(puzzle_input: &str) -> Vec<String> {
    let ranges: Vec<String> = puzzle_input.split(',').map(|r| r.to_string()).collect();
    ranges
}

fn read_file(file_path: &str) -> String {
    fs::read_to_string(file_path).unwrap()
}

fn main() {
    let file_path = "./input.txt";

    let puzzle_input = read_file(file_path);
    let puzzle_input = puzzle_input.strip_suffix('\n').unwrap();

    let ranges: Vec<String> = split_into_ranges(puzzle_input);
    let result = sum_of_all_invalid_ids(ranges);
    println!("Solution: {}", result);
}
