pub mod read_input;

use crate::read_input::*;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet},
};

fn main() {
    let input_data: Vec<String> = read_input("input.txt");
    println!("Challenge one:");
    println!("{}", challenge_one(input_data.clone()));
    println!("Challenge two:");
    println!("{}", challenge_two(input_data));
}

fn _abs_diff(a: usize, b: usize) -> usize {
    match a >= b {
        true => a - b,
        false => b - a,
    }
}

fn challenge_one(data: Vec<String>) -> i64 {
    let mut recursive = HashMap::new();
    let mut mundane = HashMap::new();
    let mut room_size = 0;
    let mut stage = 0;
    let mut room_name: char = 0 as char;
    let mut recursive_room = Vec::new();
    let mut mundane_room = Vec::new();
    for line in data {
        match stage {
            0 => {
                if line.is_empty() {
                    stage = 1;
                    continue;
                }
                room_name = line.chars().collect::<Vec<char>>()[6];
            }
            1 => {
                if line.is_empty() {
                    stage = 2;
                    continue;
                }
                if room_size == 0 {
                    room_size = line.len();
                }
                recursive_room.push(line.chars().collect::<Vec<char>>());
            }
            2 => {
                if line.is_empty() {
                    stage = 3;
                    continue;
                }
                mundane_room.push(line.chars().collect::<Vec<char>>());
            }
            _ => {
                stage = 0;
                recursive.insert(room_name, recursive_room);
                mundane.insert(room_name, mundane_room);
                recursive_room = Vec::new();
                mundane_room = Vec::new();
                continue;
            }
        }
    }
    recursive.insert(room_name, recursive_room);
    mundane.insert(room_name, mundane_room);
    let edges = [
        (room_size - 1, room_size / 2),
        (room_size / 2, 0),
        (room_size / 2, room_size - 1),
        (0, room_size / 2),
    ];

    let mut mund_distances = HashMap::new();
    for i in mundane.keys() {
        let mut frontier = BinaryHeap::new();
        let mut visited = HashSet::new();
        for j in 0..edges.len() {
            frontier.push(Reverse((0, edges[j], j)));
            visited.insert((edges[j], j));
        }
        let mut dists: [[usize; 4]; 4] = [[0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]];
        let mut found = 0;
        while !frontier.is_empty() {
            let Reverse((dist, coord, org)) = frontier.pop().unwrap();
            if edges.contains(&coord) {
                let face = edges.iter().position(|x| *x == coord).unwrap();
                dists[org][face] = dist;
                found += 1;
                if found >= 16 {
                    break;
                }
            }

            let mut next_coords = Vec::new();
            if coord.0 < room_size - 1 {
                next_coords.push((coord.0 + 1, coord.1));
            }
            if coord.1 > 0 {
                next_coords.push((coord.0, coord.1 - 1));
            }
            if coord.1 < room_size - 1 {
                next_coords.push((coord.0, coord.1 + 1));
            }
            if coord.0 > 0 {
                next_coords.push((coord.0 - 1, coord.1));
            }

            for next_coord in next_coords {
                if mundane[i][next_coord.1][next_coord.0] == '.'
                    && !visited.contains(&(next_coord, org))
                {
                    visited.insert((next_coord, org));
                    frontier.push(Reverse((dist + 1, next_coord, org)));
                }
            }
        }
        mund_distances.insert(*i, dists);
    }

    let mut distances = Vec::new();
    distances.push(mund_distances);
    for level in 0..9 {
        let mut rec_distances = HashMap::new();
        for i in recursive.keys() {
            let mut frontier = BinaryHeap::new();
            let mut visited = HashSet::new();
            for j in 0..edges.len() {
                frontier.push(Reverse((0, edges[j], j, j)));
                visited.insert((edges[j], j));
            }
            let mut dists: [[usize; 4]; 4] =
                [[0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]];
            let mut found = 0;
            while !frontier.is_empty() {
                let Reverse((dist, coord, org, dir)) = frontier.pop().unwrap();
                if edges.contains(&coord) {
                    let face = edges.iter().position(|x| *x == coord).unwrap();
                    let this_cell = recursive[i][coord.1][coord.0];
                    let this_dist = distances[level][&this_cell][dir][face];
                    dists[org][face] = dist + this_dist;
                    found += 1;
                    if found >= 16 {
                        break;
                    }
                }

                let mut next_coords = Vec::new();
                next_coords.push(match coord.0 < room_size - 1 {
                    true => Some((coord.0 + 1, coord.1)),
                    false => None,
                });
                next_coords.push(match coord.1 > 0 {
                    true => Some((coord.0, coord.1 - 1)),
                    false => None,
                });
                next_coords.push(match coord.1 < room_size - 1 {
                    true => Some((coord.0, coord.1 + 1)),
                    false => None,
                });
                next_coords.push(match coord.0 > 0 {
                    true => Some((coord.0 - 1, coord.1)),
                    false => None,
                });

                for j in 0..next_coords.len() {
                    if next_coords[j].is_none() {
                        continue;
                    }
                    let next_coord = next_coords[j].unwrap();
                    let this_cell = recursive[i][coord.1][coord.0];
                    let this_dist = distances[level][&this_cell][dir][j];
                    if this_dist > 0 && !visited.contains(&(next_coord, org)) {
                        visited.insert((next_coord, org));
                        frontier.push(Reverse((dist + this_dist + 1, next_coord, org, 3 - j)));
                    }
                }
            }
            rec_distances.insert(*i, dists);
        }
        distances.push(rec_distances);
    }

    distances.last().unwrap()[&'T'][3][0] as i64
}

fn challenge_two(_data: Vec<String>) -> i64 {
    println!("Teehee, it's the last day, so there is no code for part 2!");

    0
}
