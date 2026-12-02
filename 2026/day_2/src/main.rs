pub mod read_input;

use crate::read_input::*;
use std::collections::HashMap;

fn main() {
    let input_data: Vec<String> = read_input("input.txt");
    println!("Challenge one:\r\n{}", challenge_one(input_data.clone()));
    println!("Challenge two:\r\n{}", challenge_two(input_data));
}

const WAYPOINTS: &str = "roygbv";

fn make_map() -> HashMap<(char, char), u8> {
    let mut mapping: HashMap<(char, char), u8> =
        HashMap::with_capacity(WAYPOINTS.len() * WAYPOINTS.len());
    let chars: Vec<char> = WAYPOINTS.chars().collect();
    for i in 0..WAYPOINTS.len() {
        for j in 0..WAYPOINTS.len() {
            let diff = match j == i {
                true => WAYPOINTS.len(),
                false => match j > i {
                    true => j - i,
                    false => WAYPOINTS.len() - (i - j),
                },
            };
            mapping.insert((chars[i], chars[j]), diff as u8);
        }
    }
    mapping
}

fn challenge_one(data: Vec<String>) -> i64 {
    let mapping = make_map();
    let mut curr_wp: char = 'r';
    let mut subtotal: u64 = 0;
    for c in data[0].chars() {
        let path = (curr_wp, c);
        subtotal += *(mapping.get(&path).unwrap()) as u64;
        curr_wp = c;
    }
    subtotal as i64
}

fn challenge_two(data: Vec<String>) -> i64 {
    let mapping = make_map();
    let mut curr_wp: char = 'r';
    let mut subtotal: u64 = 0;

    let mut counts: HashMap<char, u64> = HashMap::with_capacity(WAYPOINTS.len());
    for c in WAYPOINTS.chars() {
        counts.insert(c, 0);
    }
    for c in data[0].chars() {
        counts.insert(c, counts[&c] + 1);
    }
    while counts.len() > 0 {
        let mut furthest = curr_wp;
        let mut max_dist = 0;
        for c in counts.keys() {
            let pair = (curr_wp, *c);
            let dist = *mapping.get(&pair).unwrap();
            if dist > max_dist {
                max_dist = dist;
                furthest = *c;
            }
        }
        let count = counts.remove(&furthest).unwrap();
        if count > 0 {
            let dist = max_dist as u64 + (count - 1) * (WAYPOINTS.len() as u64);
            subtotal += dist as u64;
            curr_wp = furthest;
        }
    }
    subtotal as i64
}
