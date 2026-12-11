pub mod read_input;

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet},
};

use crate::read_input::*;

fn main() {
    let input_data: Vec<String> = read_input("input.txt");
    println!("Challenge one:");
    println!("{}", challenge_one(input_data.clone()));
    println!("Challenge two:");
    println!("{}", challenge_two(input_data));
}

fn parse_grid(
    data: Vec<String>,
) -> Vec<(
    HashMap<(usize, usize), Vec<Option<(usize, usize)>>>,
    Vec<(usize, usize)>,
    Vec<(usize, usize)>,
)> {
    let mut collection = Vec::new();
    let mut adjacency: HashMap<(usize, usize), Vec<Option<(usize, usize)>>> = HashMap::new();
    let mut robots: Vec<(usize, usize)> = Vec::new();
    let mut shelters: Vec<(usize, usize)> = Vec::new();
    let mut lines = Vec::new();
    for line in data {
        lines.push(line.chars().collect::<Vec<char>>());
    }

    let mut last_reset = 0;
    for y in 0..lines.len() {
        if lines[y].is_empty() {
            collection.push((adjacency, robots, shelters));
            adjacency = HashMap::new();
            robots = Vec::new();
            shelters = Vec::new();
            last_reset = y + 1;
        }
        for x in 0..lines[y].len() {
            if lines[y][x] != '#' {
                let mut adj = Vec::new();
                if lines[y - 1][x] != '#' {
                    adj.push(Some((x, y - last_reset - 1)));
                } else {
                    adj.push(None);
                }
                if lines[y + 1][x] != '#' {
                    adj.push(Some((x, y - last_reset + 1)));
                } else {
                    adj.push(None);
                }
                if lines[y][x - 1] != '#' {
                    adj.push(Some((x - 1, y - last_reset)));
                } else {
                    adj.push(None);
                }
                if lines[y][x + 1] != '#' {
                    adj.push(Some((x + 1, y - last_reset)));
                } else {
                    adj.push(None);
                }
                adjacency.insert((x, y - last_reset), adj);

                if lines[y][x] == '@' {
                    robots.push((x, y - last_reset));
                } else if lines[y][x] == 'S' {
                    shelters.push((x, y - last_reset));
                }
            }
        }
    }
    collection.push((adjacency, robots, shelters));
    collection
}

fn abs(a: i64) -> i64 {
    match a >= 0 {
        true => a,
        false => -a,
    }
}

fn heur(me: (usize, usize), you: (usize, usize)) -> i64 {
    return abs(you.0 as i64 - me.0 as i64) + abs(you.1 as i64 - me.1 as i64);
}

fn robot_path_to_shelter(
    map: &HashMap<(usize, usize), Vec<Option<(usize, usize)>>>,
    start: (usize, usize),
    dest: (usize, usize),
) -> Vec<usize> {
    let mut frontier = BinaryHeap::new();
    let mut visited = HashSet::new();
    frontier.push(Reverse((heur(start, dest), start.clone(), Vec::new())));
    visited.insert(start.clone());
    while !frontier.is_empty() {
        let Reverse((_score, state, hist)) = frontier.pop().unwrap();
        if dest == state {
            return hist;
        }
        for i in 0..map[&state].len() {
            let j = map[&state][i];
            if j.is_some() && !visited.contains(&j.unwrap()) {
                let mut new_hist = hist.clone();
                new_hist.push(i);
                frontier.push(Reverse((
                    hist.len() as i64 + 1 + heur(j.unwrap(), dest),
                    j.unwrap().clone(),
                    new_hist,
                )));
                visited.insert(j.unwrap().clone());
            }
        }
    }
    Vec::new()
}

fn challenge_one(data: Vec<String>) -> i64 {
    let regions = parse_grid(data);
    let mut answer = 1;
    for (map, robots, shelters) in regions {
        // println!("{:?}, {:?}, {:?}", map, robots, shelters);
        let mut reg_dist = 0;
        for i in 0..robots.len() {
            let path = robot_path_to_shelter(&map, robots[i], shelters[i]);
            reg_dist += path.len() as i64;
        }
        answer *= reg_dist;
    }
    answer
}

fn challenge_two(data: Vec<String>) -> i64 {
    let regions = parse_grid(data);
    let mut answer = 1;
    for (map, robots, shelters) in regions {
        // println!("{:?}, {:?}, {:?}", map, robots, shelters);
        let mut reg_dist = 0;
        let mut frontier = BinaryHeap::new();
        let mut visited = HashSet::new();
        let mut init_heuristic = 0;
        for i in 0..robots.len() {
            // let dist = robot_dist_to_shelter(&map, robots[i], shelters[i]);
            // if dist > heuristic {
            //     heuristic = dist;
            // }
            if heur(robots[i], shelters[i]) > init_heuristic {
                init_heuristic = heur(robots[i], shelters[i]);
            }
        }
        frontier.push(Reverse((init_heuristic, Vec::new(), robots.clone())));
        visited.insert(robots.clone());
        let mut high_score = 0;
        while !frontier.is_empty() {
            let Reverse((_score, path, state)) = frontier.pop().unwrap();
            if shelters == state {
                let dist = path.len();
                println!("Distance: {dist}");
                let path_str = path
                    .iter()
                    .map(|x| ['U', 'D', 'L', 'R'][*x])
                    .collect::<String>();
                println!("Solution ({}): {:?}", _score, path_str);
                reg_dist += dist as i64;
                break;
            }
            if _score > high_score {
                let path_str = path
                    .iter()
                    .map(|x| ['U', 'D', 'L', 'R'][*x])
                    .collect::<String>();
                println!("New high score ({}): {:?}", _score, path_str);
                high_score = _score;
            }
            for i in 0..4 {
                let mut next_path = path.clone();
                next_path.push(i);
                let mut next_state = state.clone();
                for j in 0..state.len() {
                    *next_state.get_mut(j).unwrap() = match map[&state[j]][i] {
                        Some(x) => x,
                        None => state[j],
                    };
                }
                let mut heuristic = 0;
                for j in 0..robots.len() {
                    // let dist = robot_dist_to_shelter(&map, robots[j], shelters[j]);
                    // if dist > heuristic {
                    //     heuristic = dist;
                    // }
                    if heur(next_state[j], shelters[j]) > heuristic {
                        heuristic = heur(next_state[j], shelters[j]);
                    }
                }
                if !visited.contains(&next_state) {
                    frontier.push(Reverse((
                        next_path.len() as i64 + heuristic,
                        next_path,
                        next_state.clone(),
                    )));
                    // visited.insert(next_state);
                }
                visited.insert(state.clone());
            }
        }
        answer *= reg_dist;

        // let mut indv_paths = Vec::new();
        // for i in 0..robots.len() {
        //     indv_paths.push(robot_path_to_shelter(&map, robots[i], shelters[i]));
        // }

        // let mut frontier = BinaryHeap::new();
        // let mut visited = HashSet::new();
        // let mut heuristic = 0;
        // for i in 0..robots.len() {
        //     if indv_paths[i].len() > heuristic {
        //         heuristic = indv_paths[i].len();
        //     }
        // }
        // frontier.push(Reverse((
        //     heuristic,
        //     0,
        //     indv_paths.clone(),
        //     robots.clone(),
        //     Vec::new(),
        // )));
        // visited.insert(indv_paths.clone());

        // while !frontier.is_empty() {
        //     let Reverse((_score, dist, rem_paths, pos, path)) = frontier.pop().unwrap();
        //     visited.insert(rem_paths.clone());

        //     if pos == shelters {
        //         answer *= dist as i64;
        //         println!("Distance: {dist}");
        //         let mut path_taken = String::new();
        //         for i in path {
        //             path_taken.push(match i {
        //                 0 => 'U',
        //                 1 => 'D',
        //                 2 => 'L',
        //                 3 => 'R',
        //                 _ => 'X',
        //             });
        //         }
        //         println!("Path: {path_taken}");
        //         println!("{:?}", pos);
        //         break;
        //     }

        //     for i in 0..rem_paths.len() {
        //         if rem_paths[i].is_empty() {
        //             continue;
        //         }
        //         let next_move = rem_paths[i][0];
        //         let mut next_rem = rem_paths.clone();
        //         let mut next_pos = pos.clone();
        //         let mut heuristic = 0;
        //         for j in 0..next_rem.len() {
        //             if !next_rem[j].is_empty() && next_rem[j][0] == next_move {
        //                 *next_pos.get_mut(j).unwrap() = map[&pos[j]][next_move].unwrap().clone();
        //                 next_rem.get_mut(j).unwrap().remove(0);
        //             } else if map[&pos[j]][next_move].is_some() {
        //                 *next_pos.get_mut(j).unwrap() = map[&pos[j]][next_move].unwrap().clone();
        //                 next_rem.get_mut(j).unwrap().insert(
        //                     0,
        //                     match next_move % 2 {
        //                         0 => next_move + 1,
        //                         1 => next_move - 1,
        //                         _ => next_move,
        //                     },
        //                 );
        //             }
        //             if next_rem[j].len() > heuristic {
        //                 heuristic = next_rem[j].len();
        //             }
        //             // heuristic += next_rem[j].len();
        //         }
        //         let mut next_path = path.clone();
        //         next_path.push(next_move);
        //         frontier.push(Reverse((
        //             dist + heuristic + 1,
        //             dist + 1,
        //             next_rem,
        //             next_pos,
        //             next_path,
        //         )));
        //     }
        // }
    }
    answer
}
