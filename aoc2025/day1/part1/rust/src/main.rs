// rust solution for advent of code 2025 day 1

use std::fs;

struct Dial {
    position: i32,
    count_pointing_zero: i32,
}

impl Dial {
    fn new(pos: i32) -> Self {
        Dial {
            position: pos,
            count_pointing_zero: 0,
        }
    }

    fn rotate_right(&mut self, steps: i32) {
        self.position = (self.position + steps) % 100;
    }

    fn rotate_left(&mut self, steps: i32) {
        let new_position = self.position - (steps % 100);

        if new_position >= 0 {
            self.position = new_position;
        } else {
            self.position = 100 + new_position; // new_position is negative
        }
    }

    fn enter_rotation_sequence(&mut self, rotation_sequence: Vec<&str>) {
        for rotation in rotation_sequence.into_iter() {
            let (direction, steps_as_str) = rotation.split_at(1);
            let steps: i32 = steps_as_str.parse().unwrap();

            match direction {
                "L" => self.rotate_left(steps),
                "R" => self.rotate_right(steps),
                _ => panic!("Direction is neither L or R"),
            }

            if self.position == 0 {
                self.count_pointing_zero += 1;
            }
            //println!("Current position: {}, Current counter: {}", self.position, self.count_pointing_zero);
        }
    }
}

fn read_lines(file_path: &str) -> Vec<String> {
    let contents = fs::read_to_string(file_path).unwrap();
    contents.lines().map(|line| line.to_string()).collect()
}

fn main() {
    let file_path = "./input.txt";

    let lines: Vec<String> = read_lines(file_path);
    let sequence: Vec<&str> = lines.iter().map(|line| line.as_str()).collect();

    let mut dial = Dial::new(50);
    dial.enter_rotation_sequence(sequence);
    let solution = dial.count_pointing_zero;

    println!("Solution: {}", solution);
}
