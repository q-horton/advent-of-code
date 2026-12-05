pub mod read_input;

use crate::read_input::*;
use std::collections::{HashSet, VecDeque};

fn main() {
    let input_data: Vec<String> = read_input("input.txt");
    println!("Challenge one:\r\n{}", challenge_one(input_data.clone()));
    println!("Challenge two:\r\n{}", challenge_two(input_data));
}

fn action_button(button: &str, curr_val: i64) -> i64 {
    let contents: &str = &button[1..(button.len() - 1)];

    if contents.parse::<i64>().is_ok() {
        return 10 * curr_val + contents.parse::<i64>().unwrap();
    } else if contents.chars().next() == Some('*') {
        return curr_val * contents[1..contents.len()].parse::<i64>().unwrap();
    } else if contents.chars().next() == Some('/') {
        return curr_val / contents[1..contents.len()].parse::<i64>().unwrap();
    } else if contents.contains("->") {
        let mut vars = contents.split("->");
        let a = vars.next().unwrap();
        let b = vars.next().unwrap();
        let new_val = curr_val.to_string().replace(a, b);
        return new_val.parse::<i64>().unwrap();
    } else if contents == "oct" {
        return format!("{:o}", curr_val).parse::<i64>().unwrap();
    } else if contents == "bksp" {
        return curr_val / 10;
    }

    0
}

fn challenge_one(data: Vec<String>) -> i64 {
    let buttons: Vec<&str> = data[0].split_terminator(' ').collect();

    let mut options: HashSet<i64> = HashSet::new();
    for i in buttons.clone() {
        let val_i = action_button(i, 0);
        for j in buttons.clone() {
            let val_j = action_button(j, val_i);
            for k in buttons.clone() {
                options.insert(action_button(k, val_j));
            }
        }
    }

    let mut sum: i64 = 0;

    for i in options {
        sum += i;
    }

    sum
}

fn challenge_two(data: Vec<String>) -> i64 {
    let buttons: Vec<&str> = data[0].split_terminator(' ').collect();

    let mut options: HashSet<i64> = HashSet::new();
    let mut frontier: VecDeque<i64> = VecDeque::new();
    frontier.push_back(0);
    while !frontier.is_empty() {
        let node = frontier.pop_front().unwrap();
        options.insert(node);
        for b in buttons.clone() {
            let next_val = action_button(b, node);
            if next_val < 10_000 && !options.contains(&next_val) && !frontier.contains(&next_val) {
                frontier.push_back(next_val);
            }
        }
    }

    let mut sum: i64 = 0;

    for i in options {
        sum += i;
    }

    sum
}
