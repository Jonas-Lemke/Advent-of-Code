// rust solution for advent of code 2025 day 3

use std::fs;

fn sum_of_max_joltages(banks: Vec<Vec<i32>>) -> i32 {
    let mut sum = 0;
    for bank_digits in banks {
        //let bank_digits = into_vector_of_digits(bank);
        sum += max_joltage(bank_digits);
    }
    sum
}

/// determine largest joltage of a bank
fn max_joltage(bank_digits: Vec<i32>) -> i32 {
    // keep in mind the first digit can not be the last value of in the bank
    let first_digit: i32 = bank_digits[0..bank_digits.len() - 1]
        .iter()
        .max()
        .copied()
        .unwrap();
    let pos_first_digit: usize = bank_digits.iter().position(|&d| d == first_digit).unwrap();
    let second_digit = bank_digits[pos_first_digit + 1..bank_digits.len()]
        .iter()
        .max()
        .copied()
        .unwrap();
    let max_jolt = 10 * first_digit + second_digit;
    max_jolt
}

fn read_lines(file_path: &str) -> Vec<String> {
    let contents = fs::read_to_string(file_path).unwrap();
    contents.lines().map(|line| line.to_string()).collect()
}

fn main() {
    let file_path = "./input.txt";
    let lines = read_lines(file_path);

    // vector of banks where each bank is vector of its digits
    let banks: Vec<Vec<i32>> = lines
        .into_iter()
        .map(|line| {
            line.chars()
                .map(|c| c.to_digit(10).unwrap() as i32)
                .collect()
        })
        .collect();

    let result = sum_of_max_joltages(banks);
    println!("Solution {}", result);
}
