pub mod read_input;

use std::collections::{HashMap, HashSet};

use crate::read_input::*;

fn main() {
    let input_data: Vec<String> = read_input("input.txt");
    println!("Challenge one:");
    println!("{}", challenge_one(input_data.clone()));
    println!("Challenge two:");
    println!("{}", challenge_two(input_data));
}

fn add(a: Vec<i64>, b: Vec<i64>) -> Vec<i64> {
    let mut res: Vec<i64> = Vec::with_capacity(a.len());
    for i in 0..a.len() {
        res.push(a[i] + b[i]);
    }
    res
}

fn challenge_one(data: Vec<String>) -> i64 {
    let mut coords: HashMap<String, Vec<i64>> = HashMap::new();
    let mut between: HashMap<String, Vec<String>> = HashMap::new();
    let mut relative: HashMap<String, (String, Vec<i64>)> = HashMap::new();

    for line in data {
        let mut info = line.split_whitespace();
        let id: String = info.next().unwrap().to_string();
        info.next();
        let diff = info.next().unwrap();
        if diff == "at" {
            let coord: Vec<i64> = info
                .next()
                .unwrap()
                .split_terminator(',')
                .map(|x| x.parse::<i64>().unwrap())
                .collect();
            coords.insert(id, coord);
        } else if diff == "between" {
            let a = info.next().unwrap().to_string();
            info.next();
            let b = info.next().unwrap().to_string();
            between.insert(id, Vec::from([a, b]));
        } else {
            let coord: Vec<i64> = diff
                .split_terminator(',')
                .map(|x| x.parse::<i64>().unwrap())
                .collect();
            info.next();
            let anchor = info.next().unwrap().to_string();
            relative.insert(id, (anchor, coord));
        }
    }

    while !coords.contains_key("SHOVEL") {
        let mut removal: HashSet<String> = HashSet::new();
        for i in relative.keys() {
            if coords.contains_key(&relative[i].0) {
                let (anchor, rel_coords) = relative.get(i).unwrap();
                let coord = add(coords.get(anchor).unwrap().clone(), rel_coords.clone());
                coords.insert(i.clone(), coord);
                removal.insert(i.clone());
            }
        }
        for i in removal {
            relative.remove_entry(&i);
        }
        let mut removal: HashSet<String> = HashSet::new();
        for i in between.keys() {
            let mut complete = true;
            for j in between[i].clone() {
                if !coords.contains_key(&j) {
                    complete = false;
                }
            }
            if complete {
                let list = between.get(i).unwrap();
                let sum_coords = add(coords[&list[0]].clone(), coords[&list[1]].clone());
                let midpoint = Vec::from([sum_coords[0] / 2, sum_coords[1] / 2]);
                coords.insert(i.clone(), midpoint);
                removal.insert(i.clone());
            }
        }
        for i in removal {
            between.remove_entry(&i);
        }
    }

    println!("{:?}", coords["SHOVEL"]);

    0
}

fn sub(a: Vec<i64>, b: Vec<i64>) -> Vec<i64> {
    let mut res: Vec<i64> = Vec::with_capacity(a.len());
    for i in 0..a.len() {
        res.push(a[i] - b[i]);
    }
    res
}

fn challenge_two(data: Vec<String>) -> i64 {
    let mut coords: HashMap<String, Vec<i64>> = HashMap::new();
    let mut between: Vec<(String, Vec<String>)> = Vec::new();
    let mut relative: Vec<(String, (String, Vec<i64>))> = Vec::new();

    for line in data {
        let mut info = line.split_whitespace();
        let id: String = info.next().unwrap().to_string();
        info.next();
        let diff = info.next().unwrap();
        if diff == "at" {
            let coord: Vec<i64> = info
                .next()
                .unwrap()
                .split_terminator(',')
                .map(|x| x.parse::<i64>().unwrap())
                .collect();
            coords.insert(id, coord);
        } else if diff == "between" {
            let a = info.next().unwrap().to_string();
            info.next();
            let b = info.next().unwrap().to_string();
            between.push((id, Vec::from([a, b])));
        } else {
            let coord: Vec<i64> = diff
                .split_terminator(',')
                .map(|x| x.parse::<i64>().unwrap())
                .collect();
            info.next();
            let anchor = info.next().unwrap().to_string();
            relative.push((id, (anchor, coord)));
        }
    }

    let mut remaining: [usize; 2] = [relative.len(), between.len()];
    println!("{:?}", remaining);
    let mut identical: HashMap<String, Vec<String>> = HashMap::new();
    let mut removal: HashSet<usize> = HashSet::new();
    for i_idx in 0..between.len() {
        let (i, i_vars) = &between[i_idx];
        for j_idx in (i_idx + 1)..between.len() {
            let (j, j_vars) = &between[j_idx];
            let mut j_vars_reversed = j_vars.clone();
            j_vars_reversed.reverse();
            if (i_vars == j_vars || *i_vars == j_vars_reversed)
                && i != j
                && (!identical.contains_key(i) || !identical.get(i).unwrap().contains(j))
            {
                if identical.contains_key(i) {
                    let mut i_cpy = identical.get_mut(i).unwrap().clone();
                    if identical.contains_key(j) {
                        let mut j_cpy = identical.get_mut(j).unwrap().clone();
                        identical.get_mut(i).unwrap().append(&mut j_cpy);
                        identical.get_mut(j).unwrap().append(&mut i_cpy);
                    } else {
                        identical.insert(j.clone(), i_cpy);
                    }
                } else {
                    if identical.contains_key(j) {
                        let j_cpy = identical.get_mut(j).unwrap().clone();
                        identical.insert(i.clone(), j_cpy);
                    } else {
                        identical.insert(i.clone(), Vec::new());
                        identical.insert(j.clone(), Vec::new());
                    }
                }
                identical.get_mut(i).unwrap().push(j.clone());
                identical.get_mut(j).unwrap().push(i.clone());
                removal.insert(i_idx);
                removal.insert(j_idx);
            } else if i == j {
                for k_idx in 0..i_vars.len() {
                    let k = &i_vars[k_idx];
                    for l_idx in 0..j_vars.len() {
                        let l = &j_vars[l_idx];
                        if k == l {
                            let a = &i_vars[1 - k_idx];
                            let b = &j_vars[1 - l_idx];
                            if a != b
                                && (!identical.contains_key(a)
                                    || !identical.get(a).unwrap().contains(b))
                            {
                                if identical.contains_key(a) {
                                    let mut a_cpy = identical.get_mut(a).unwrap().clone();
                                    if identical.contains_key(b) {
                                        let mut b_cpy = identical.get_mut(b).unwrap().clone();
                                        identical.get_mut(a).unwrap().append(&mut b_cpy);
                                        identical.get_mut(b).unwrap().append(&mut a_cpy);
                                    } else {
                                        identical.insert(b.clone(), a_cpy);
                                    }
                                } else {
                                    if identical.contains_key(b) {
                                        let b_cpy = identical.get_mut(b).unwrap().clone();
                                        identical.insert(a.clone(), b_cpy);
                                    } else {
                                        identical.insert(a.clone(), Vec::new());
                                        identical.insert(b.clone(), Vec::new());
                                    }
                                }
                                identical.get_mut(a).unwrap().push(b.clone());
                                identical.get_mut(b).unwrap().push(a.clone());
                                removal.insert(i_idx);
                                removal.insert(j_idx);
                            }
                        }
                    }
                }
            }
        }
    }
    let mut removal: Vec<usize> = removal.iter().map(|x| *x).collect();
    removal.sort();
    removal.reverse();
    for i in removal {
        between.remove(i);
    }

    let mut change = true;
    while change {
        change = false;
        let backup = identical.clone();
        for (i, i_vals) in &mut identical {
            for j in i_vals.clone() {
                for k in &backup[&j] {
                    if i != k && !i_vals.contains(&k) {
                        i_vals.push(k.clone());
                        change = true;
                    }
                }
            }
        }
    }
    println!("Identical: {:?}", identical);

    let backup = coords.clone();
    for i in backup.keys() {
        if identical.contains_key(i) {
            for j in &identical[i] {
                coords.insert(j.clone(), coords[i].clone());
            }
        }
    }

    remaining[0] = relative.len();
    remaining[1] = between.len();
    println!("{:?}", remaining);
    while !coords.contains_key("X") {
        let mut removal: HashSet<usize> = HashSet::new();
        for idx in 0..relative.len() {
            let (i, (anchor, rel_coords)) = &relative[idx];
            if coords.contains_key(anchor) {
                let coord = add(coords[anchor].clone(), rel_coords.clone());
                coords.insert(i.clone(), coord.clone());
                if identical.contains_key(i) {
                    for val in &identical[i] {
                        coords.insert(val.clone(), coord.clone());
                    }
                }
                removal.insert(idx);
            } else if coords.contains_key(i) {
                let coord = sub(coords[i].clone(), rel_coords.clone());
                coords.insert(anchor.clone(), coord.clone());
                if identical.contains_key(anchor) {
                    for val in &identical[anchor] {
                        coords.insert(val.clone(), coord.clone());
                    }
                }
                removal.insert(idx);
            }
        }
        let mut removal: Vec<usize> = removal.iter().map(|x| *x).collect();
        removal.sort();
        removal.reverse();
        for i in removal {
            relative.remove(i);
        }
        let mut removal: HashSet<usize> = HashSet::new();
        for idx in 0..between.len() {
            let (i, list) = &between[idx];
            let mut complete = true;
            let mut almost_complete = true;
            let mut good = Vec::new();
            let mut bad = 0;
            for j in 0..list.len() {
                if !coords.contains_key(&list[j]) {
                    if !complete {
                        almost_complete = false;
                        break;
                    }
                    complete = false;
                    bad = j;
                } else {
                    good.push(&list[j]);
                }
            }
            if complete {
                let sum_coords = add(coords[good[0]].clone(), coords[good[1]].clone());
                let midpoint = Vec::from([sum_coords[0] / 2, sum_coords[1] / 2]);
                coords.insert(i.clone(), midpoint.clone());
                if identical.contains_key(i) {
                    for val in &identical[i] {
                        coords.insert(val.clone(), midpoint.clone());
                    }
                }
                removal.insert(idx);
            } else if almost_complete && coords.contains_key(i) {
                let diff = sub(coords[i].clone(), coords[good[0]].clone());
                let sum_coords = add(coords[i].clone(), diff);
                let id = &(between[idx].1)[bad];
                coords.insert(id.clone(), sum_coords.clone());
                if identical.contains_key(id) {
                    for val in &identical[id] {
                        coords.insert(val.clone(), sum_coords.clone());
                    }
                }
                removal.insert(idx);
            }
        }
        let mut removal: Vec<usize> = removal.iter().map(|x| *x).collect();
        removal.sort();
        removal.reverse();
        for i in removal {
            between.remove(i);
        }
        if remaining == [relative.len(), between.len()] {
            break;
        }
        remaining[0] = relative.len();
        remaining[1] = between.len();
        println!("{:?}", remaining);
    }
    println!("{:?}", coords.keys().collect::<Vec<&String>>());
    // println!("{:?}", relative);
    // println!("{:?}", between);
    for i in coords.keys() {
        if identical.contains_key(i) {
            for j in identical.get(i).unwrap() {
                if !coords.contains_key(j) {
                    println!(
                        "Riot, {i} has coordinates {:?}, but {j} doesn't have any",
                        coords.get(i).unwrap()
                    );
                }
            }
        }
    }
    println!(
        "Answer: {:?}",
        coords.get("X").unwrap_or(&Vec::from([-1, -1]))
    );
    0
}
