pub mod read_input;

use crate::read_input::*;

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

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

    let mut priority: BinaryHeap<(i64, i64)> = BinaryHeap::with_capacity(mapping.len());
    for (value, count) in mapping {
        priority.push((count, value));
    }
    let mut mul: i64 = 1;
    for _ in 0..3 {
        let (_, v) = priority.pop().unwrap();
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

    let mut priority: BinaryHeap<Reverse<(i64, i64)>> = BinaryHeap::with_capacity(mapping.len());
    for (value, count) in mapping {
        priority.push(Reverse((count, value)));
    }
    let mut mul: i64 = 1;
    for _ in 0..3 {
        let Reverse((_, v)) = priority.pop().unwrap();
        mul *= v;
    }

    mul
}
