pub mod read_input;

use std::collections::{HashMap, HashSet};
use symplex::prelude::*;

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

struct Point {
    x: Ex,
    y: Ex,
}

fn challenge_two(data: Vec<String>) -> i64 {
    let ctx = Context::new();
    let mut points: HashMap<String, Point> = HashMap::new();
    let mut eqns: Vec<Equation> = Vec::new();
    let mut vars: Vec<Ex> = Vec::new();

    let line_num = data.len();

    for line in data {
        let mut info = line.split_whitespace();
        let id: String = info.next().unwrap().to_string();
        if !points.contains_key(&id) {
            let id_x = ctx.symbol(&format!("{}x", &id));
            let id_y = ctx.symbol(&format!("{}y", &id));
            vars.push(id_x.clone());
            vars.push(id_y.clone());
            points.insert(id.clone(), Point { x: id_x, y: id_y });
        }
        info.next();
        let diff = info.next().unwrap();
        if diff == "at" {
            let coord: Vec<i64> = info
                .next()
                .unwrap()
                .split_terminator(',')
                .map(|x| x.parse::<i64>().unwrap())
                .collect();
            eqns.push(Equation::new(points[&id].x.clone(), ctx.int(coord[0])));
            eqns.push(Equation::new(points[&id].y.clone(), ctx.int(coord[1])));
        } else if diff == "between" {
            let a = info.next().unwrap().to_string();
            if !points.contains_key(&a) {
                let a_x = ctx.symbol(&format!("{}x", &a));
                let a_y = ctx.symbol(&format!("{}y", &a));
                vars.push(a_x.clone());
                vars.push(a_y.clone());
                points.insert(a.clone(), Point { x: a_x, y: a_y });
            }
            info.next();
            let b = info.next().unwrap().to_string();
            if !points.contains_key(&b) {
                let b_x = ctx.symbol(&format!("{}x", &b));
                let b_y = ctx.symbol(&format!("{}y", &b));
                vars.push(b_x.clone());
                vars.push(b_y.clone());
                points.insert(b.clone(), Point { x: b_x, y: b_y });
            }
            eqns.push(Equation::new(
                (&points[&a].x + &points[&b].x) / 2,
                points[&id].x.clone(),
            ));
            eqns.push(Equation::new(
                (&points[&a].y + &points[&b].y) / 2,
                points[&id].y.clone(),
            ));
        } else {
            let coord: Vec<i64> = diff
                .split_terminator(',')
                .map(|x| x.parse::<i64>().unwrap())
                .collect();
            info.next();
            let anchor = info.next().unwrap().to_string();
            if !points.contains_key(&anchor) {
                let anchor_x = ctx.symbol(&format!("{}x", &anchor));
                let anchor_y = ctx.symbol(&format!("{}y", &anchor));
                vars.push(anchor_x.clone());
                vars.push(anchor_y.clone());
                points.insert(
                    anchor.clone(),
                    Point {
                        x: anchor_x,
                        y: anchor_y,
                    },
                );
            }
            eqns.push(Equation::new(
                &points[&anchor].x + coord[0],
                points[&id].x.clone(),
            ));
            eqns.push(Equation::new(
                &points[&anchor].y + coord[1],
                points[&id].y.clone(),
            ));
        }
    }

    println!(
        "{}, {}, {}, {}",
        line_num,
        eqns.len(),
        points.len(),
        vars.len()
    );

    let var = "X";
    let sol = linsolve(&eqns, &vars).unwrap();
    let x = sol.get(&points[var].x).unwrap();
    let y = sol.get(&points[var].y).unwrap();
    println!("{},{}", x.as_i64().unwrap(), y.as_i64().unwrap());

    0
}
