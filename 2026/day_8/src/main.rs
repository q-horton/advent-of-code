pub mod read_input;

use crate::read_input::*;

fn main() {
    let input_data: Vec<String> = read_input("input.txt");
    println!("Challenge one:");
    println!("{}", challenge_one(input_data.clone()));
    println!("Challenge two:");
    println!("{}", challenge_two(input_data));
}

fn parse_input(data: Vec<String>) -> (String, usize, usize) {
    let mut line1 = data[0].split_terminator(':');
    line1.next();
    let seed: String = line1.next().unwrap().trim().to_string();
    let mut line2 = data[1].split_terminator(':');
    line2.next();
    let start = line2.next().unwrap().trim().parse::<usize>().unwrap();
    let mut line3 = data[2].split_terminator(':');
    line3.next();
    let length = line3.next().unwrap().trim().parse::<usize>().unwrap();
    (seed, start, length)
}

fn challenge_one(data: Vec<String>) -> i64 {
    let (seed, start, length) = parse_input(data);
    let mut string: Vec<char> = seed.clone().chars().collect();
    let mut i = 0;
    while string.len() < start + length {
        let mut segment: Vec<char> = string[i..=(2 * i)].into();
        segment.reverse();
        string.append(&mut segment);
        i += 1;
    }
    let answer: String = string[(start - 1)..(start + length - 1)].iter().collect();
    println!("{}", answer);
    0
}

fn init_char(seed: &Vec<char>, index: usize) -> char {
    if index <= seed.len() {
        return seed[index - 1];
    }

    let added_idx = index - seed.len();
    let mut i = 0;
    while i * (i + 1) < 2 * added_idx {
        i += 1;
    }
    let earlier_index = 2 * i - (added_idx - (i * (i - 1) / 2));

    init_char(seed, earlier_index)
}

fn challenge_two(data: Vec<String>) -> i64 {
    let (seed, start, length) = parse_input(data);
    let start = start + 100000000000000;
    let seed_arr = seed.chars().collect::<Vec<char>>();
    let mut string: String = String::new();
    for i in start..(start + length) {
        string.push(init_char(&seed_arr, i));
    }
    println!("{}", string);
    0
}
