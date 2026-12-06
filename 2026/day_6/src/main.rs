pub mod read_input;

use std::collections::{HashMap, HashSet, VecDeque};

use crate::read_input::*;

fn main() {
    let input_data: Vec<String> = read_input("input.txt");
    println!("Challenge one:");
    println!("{}", challenge_one(input_data.clone()));
    println!("Challenge two:");
    println!("{}", challenge_two(input_data));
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

    let mut corners: Vec<i64> = Vec::new();
    for light in connections.keys() {
        if connections.get(light).unwrap().len() == 2 {
            corners.push(*light);
        }
    }

    let mut frontier: VecDeque<(i64, usize)> = VecDeque::new();
    let mut distances: HashMap<i64, [i64; 4]> = HashMap::with_capacity(connections.len());
    let mut adj_corners: HashMap<i64, Vec<i64>> = HashMap::new();
    for i in connections.keys() {
        distances.insert(*i, [-1, -1, -1, -1]);
    }
    for i in 0..corners.len() {
        frontier.push_back((corners[i], i));
        distances.get_mut(&corners[i]).unwrap()[i] = 0;
        adj_corners.insert(corners[i], Vec::new());
    }

    let mut side = 0;
    while !frontier.is_empty() {
        let (node, org) = frontier.pop_front().unwrap();
        let dist = distances.get(&node).unwrap()[org];
        if corners.contains(&node) && dist > 0 && (side == 0 || side >= dist) {
            side = dist;
            adj_corners.get_mut(&node).unwrap().push(corners[org]);
        }
        for adj in connections.get(&node).unwrap() {
            if !frontier.contains(&(*adj, org)) && distances[adj][org] == -1 {
                frontier.push_back((*adj, org));
                distances.get_mut(adj).unwrap()[org as usize] = dist + 1;
            }
        }
    }

    let anchors = [(47, 30), (29, 59), (56, 35)];

    let mut top_leftable = [true, true, true, true];
    for i in 0..corners.len() {
        let offset = anchors[0].0 + anchors[0].1 - distances[&1][i];
        for j in 0..anchors.len() {
            if anchors[j].0 + anchors[j].1 - distances[&(j as i64 + 1)][i] != offset {
                top_leftable[i] = false;
            }
        }
    }
    let mut corner_idxs = [[0, 0], [0, 0]];
    for i in 0..top_leftable.len() {
        if top_leftable[i] {
            corner_idxs[0][0] = i;
        }
    }
    for i in 0..corners.len() {
        if i == corner_idxs[0][0] {
            continue;
        } else if distances[&corners[i]][corner_idxs[0][0]] == 2 * side {
            corner_idxs[1][1] = i;
        } else {
            let dx =
                anchors[0].0 - (distances[&1][corner_idxs[0][0]] + distances[&1][i] - side) / 2;
            if anchors[1].0 - dx == (distances[&2][corner_idxs[0][0]] + distances[&2][i] - side) / 2
            {
                corner_idxs[1][0] = i;
            } else {
                corner_idxs[0][1] = i;
            }
        }
    }

    let dx = anchors[0].0
        - (distances[&1][corner_idxs[0][0]] + distances[&1][corner_idxs[1][0]] - side) / 2;
    let dy = anchors[0].1
        - (distances[&1][corner_idxs[0][0]] + distances[&1][corner_idxs[0][1]] - side) / 2;

    let x =
        (distances[&2026][corner_idxs[0][0]] + distances[&2026][corner_idxs[1][0]] - side) / 2 + dx;
    let y =
        (distances[&2026][corner_idxs[0][0]] + distances[&2026][corner_idxs[0][1]] - side) / 2 + dy;

    println!("{x},{y}");

    0
}
