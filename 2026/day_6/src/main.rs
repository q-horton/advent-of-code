pub mod read_input;

use std::collections::{HashMap, HashSet, VecDeque};

use crate::read_input::*;

fn main() {
    let input_data: Vec<String> = read_input("input.txt");
    println!("Challenge one:\r\n{}", challenge_one(input_data.clone()));
    println!("Challenge two:\r\n{}", challenge_two(input_data));
}

fn challenge_one(data: Vec<String>) -> i64 {
    let mut connections: HashMap<i64, Vec<i64>> = HashMap::with_capacity(data.len());

    for line in data {
        let mut parts = line.split_terminator('-');
        let id = parts.next().unwrap().parse::<i64>().unwrap();
        let list = parts.next().unwrap().split_terminator(',');
        if connections.get(&id).is_none() {
            connections.insert(id, Vec::new());
        }
        for id_pair in list {
            let id_num = id_pair.parse::<i64>().unwrap();
            connections.get_mut(&id).unwrap().push(id_num);
            if connections.get(&id_num).is_none() {
                connections.insert(id_num, Vec::new());
            }
            connections.get_mut(&id_num).unwrap().push(id);
        }
    }

    let mut frontier: VecDeque<i64> = VecDeque::new();
    for light in connections.keys() {
        if connections.get(light).unwrap().len() == 2 {
            frontier.push_back(*light);
        }
    }

    let mut last_checked: i64 = 0;
    let mut checked: HashSet<i64> = HashSet::with_capacity(connections.len());
    while !frontier.is_empty() {
        last_checked = frontier.pop_front().unwrap();
        checked.insert(last_checked);
        for adj in connections.get(&last_checked).unwrap() {
            if !checked.contains(adj) && !frontier.contains(adj) {
                frontier.push_back(*adj);
            }
        }
    }

    last_checked
}

fn abs(a: i64) -> i64 {
    if a >= 0 {
        return a;
    } else {
        return -a;
    }
}

fn challenge_two(data: Vec<String>) -> i64 {
    let mut connections: HashMap<i64, Vec<i64>> = HashMap::with_capacity(data.len());

    for line in data {
        let mut parts = line.split_terminator('-');
        let id = parts.next().unwrap().parse::<i64>().unwrap();
        let list = parts.next().unwrap().split_terminator(',');
        if connections.get(&id).is_none() {
            connections.insert(id, Vec::new());
        }
        for id_pair in list {
            let id_num = id_pair.parse::<i64>().unwrap();
            connections.get_mut(&id).unwrap().push(id_num);
            if connections.get(&id_num).is_none() {
                connections.insert(id_num, Vec::new());
            }
            connections.get_mut(&id_num).unwrap().push(id);
        }
    }

    let mut frontier: VecDeque<(i64, i64)> = VecDeque::new();
    frontier.push_back((1, 0));
    frontier.push_back((2, 1));
    frontier.push_back((3, 2));

    let mut distances: HashMap<i64, [i64; 3]> = HashMap::with_capacity(connections.len());
    for i in connections.keys() {
        distances.insert(*i, [-1, -1, -1]);
    }
    distances.get_mut(&1).unwrap()[0] = 0;
    distances.get_mut(&2).unwrap()[1] = 0;
    distances.get_mut(&3).unwrap()[2] = 0;
    while !frontier.is_empty() {
        let (node, org) = frontier.pop_front().unwrap();
        let dist = distances.get(&node).unwrap()[org as usize];
        for adj in connections.get(&node).unwrap() {
            if !frontier.contains(&(*adj, org)) && distances[adj][org as usize] == -1 {
                frontier.push_back((*adj, org));
                distances.get_mut(adj).unwrap()[org as usize] = dist + 1;
            }
        }
    }

    let area = connections.keys().max().unwrap();
    let mut side_length: i64 = 1;
    while side_length * side_length < *area {
        side_length += 2;
    }
    side_length += 30; // Account for not starting at (0,0) like example

    for x in 0..=side_length {
        for y in 0..=side_length {
            let a_dist = abs(x - 47) + abs(y - 30);
            let b_dist = abs(x - 29) + abs(y - 59);
            let c_dist = abs(x - 56) + abs(y - 35);
            // let a_dist = abs(x - 11) + abs(y - 20);
            // let b_dist = abs(x - 10) + abs(y - 22);
            // let c_dist = abs(x - 12) + abs(y - 20);
            let dists = [a_dist, b_dist, c_dist];
            if dists == *distances.get(&2026).unwrap() {
                // if dists == *distances.get(&7).unwrap() {
                println!("{x},{y}");
            }
        }
    }

    0
}
