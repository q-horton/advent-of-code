pub mod read_input;

use crate::read_input::*;

fn main() {
    let input_data: Vec<String> = read_input("input.txt");
    println!("Challenge one:");
    println!("{}", challenge_one(input_data.clone()));
    println!("Challenge two:");
    println!("{}", challenge_two(input_data));
}

fn challenge_one(data: Vec<String>) -> i64 {
    data.len() as i64
}

fn challenge_two(data: Vec<String>) -> i64 {
    0
}
