pub mod read_input;

use crate::read_input::*;

use std::collections::HashMap;

fn main() {
    let input_data: Vec<String> = read_input("input.txt");
    println!("Challenge one:\r\n{}", challenge_one(input_data.clone()));
    println!("Challenge two:\r\n{}", challenge_two(input_data));
}

fn challenge_one(data: Vec<String>) -> i64 {
    let mut mapping: HashMap<i64, i64> = HashMap::new();
    for line in data {
        let value = i64::from_str_radix(&line, 10).unwrap();
        if mapping.contains_key(&value) {
            mapping.insert(value, mapping[&value] + 1);
        } else {
            mapping.insert(value, 1);
        }
    }

    let mut top3: [(i64, i64); 3] = [(0, 0), (0, 0), (0, 0)];
    let mut min: i64 = -1;
    for (value, count) in mapping {
        if count > min {
            let mut local_min: i64 = -1;
            let mut pos: usize = 0;
            for i in 0..top3.len() {
                if top3[i].1 < local_min || local_min == -1 {
                    local_min = top3[i].1;
                    pos = i;
                }
            }
            top3[pos] = (value, count);
            min = -1;
            for (_, c) in top3 {
                if min == -1 || c < min {
                    min = c;
                }
            }
        }
    }

    let mut mul: i64 = 1;
    for (v, _) in top3 {
        mul *= v;
    }

    mul
}

fn challenge_two(data: Vec<String>) -> i64 {
    let mut mapping: HashMap<i64, i64> = HashMap::new();
    for line in data {
        let value = i64::from_str_radix(&line, 10).unwrap();
        if mapping.contains_key(&value) {
            mapping.insert(value, mapping[&value] + 1);
        } else {
            mapping.insert(value, 1);
        }
    }

    let mut bottom3: [(i64, i64); 3] = [(0, -1), (0, -1), (0, -1)];
    let mut length: usize = 0;
    let mut max: i64 = -1;
    for (value, count) in mapping {
        if length < 3 {
            bottom3[length] = (value, count);
            if count > max {
                max = count;
            }
        } else if count < max {
            let mut local_max: i64 = -1;
            let mut pos: usize = 0;
            for i in 0..bottom3.len() {
                if bottom3[i].1 > local_max {
                    local_max = bottom3[i].1;
                    pos = i;
                }
            }
            bottom3[pos] = (value, count);
            max = -1;
            for (_, c) in bottom3 {
                if c > max {
                    max = c;
                }
            }
        }
        length += 1;
    }

    let mut mul: i64 = 1;
    for (v, _) in bottom3 {
        mul *= v;
    }

    mul
}
