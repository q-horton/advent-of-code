pub mod read_input;

use std::collections::HashSet;

use crate::read_input::*;

fn main() {
    let input_data: Vec<String> = read_input("input.txt");
    println!("Challenge one:");
    println!("{}", challenge_one(input_data.clone()));
    println!("Challenge two:");
    println!("{}", challenge_two(input_data));
}

fn max_solve(pcb: &mut Vec<Vec<char>>) {
    let mut change: bool = true;
    while change {
        change = false;
        for y in 0..pcb.len() {
            for x in 0..pcb[y].len() {
                let cell_var = pcb[y][x];
                match cell_var {
                    '.' => {
                        if (x == pcb[y].len() - 1 || ['#', 'F', 'L', '|'].contains(&pcb[y][x + 1]))
                            && (y == pcb.len() - 1 || ['#', 'F', '7', '-'].contains(&pcb[y + 1][x]))
                        {
                            pcb.get_mut(y).unwrap()[x] = 'J';
                            change = true;
                        } else if (x == pcb[y].len() - 1
                            || ['#', 'F', 'L', '|'].contains(&pcb[y][x + 1]))
                            && (y == 0 || ['#', 'L', 'J', '-'].contains(&pcb[y - 1][x]))
                        {
                            pcb.get_mut(y).unwrap()[x] = '7';
                            change = true;
                        } else if (y == 0 || ['#', 'L', 'J', '-'].contains(&pcb[y - 1][x]))
                            && (y == pcb.len() - 1 || ['#', 'F', '7', '-'].contains(&pcb[y + 1][x]))
                        {
                            pcb.get_mut(y).unwrap()[x] = '-';
                            change = true;
                        } else if (x == 0 || ['#', '7', 'J', '|'].contains(&pcb[y][x - 1]))
                            && (x == pcb[y].len() - 1
                                || ['#', 'F', 'L', '|'].contains(&pcb[y][x + 1]))
                        {
                            pcb.get_mut(y).unwrap()[x] = '|';
                            change = true;
                        } else if (x == 0 || ['#', '7', 'J', '|'].contains(&pcb[y][x - 1]))
                            && (y == pcb.len() - 1 || ['#', 'F', '7', '-'].contains(&pcb[y + 1][x]))
                        {
                            pcb.get_mut(y).unwrap()[x] = 'L';
                            change = true;
                        } else if (x == 0 || ['#', '7', 'J', '|'].contains(&pcb[y][x - 1]))
                            && (y == 0 || ['#', 'L', 'J', '-'].contains(&pcb[y - 1][x]))
                        {
                            pcb.get_mut(y).unwrap()[x] = 'F';
                            change = true;
                        } else if x > 0 && ['F', 'L', '-'].contains(&pcb[y][x - 1]) {
                            if y > 0 && ['F', '7', '|'].contains(&pcb[y - 1][x]) {
                                pcb.get_mut(y).unwrap()[x] = 'J';
                                change = true;
                            } else if y < pcb.len() - 1 && ['J', 'L', '|'].contains(&pcb[y + 1][x])
                            {
                                pcb.get_mut(y).unwrap()[x] = '7';
                                change = true;
                            } else if x < pcb[y].len() - 1
                                && ['J', '7', '-'].contains(&pcb[y][x + 1])
                            {
                                pcb.get_mut(y).unwrap()[x] = '-';
                                change = true;
                            }
                        } else if y > 0 && ['F', '7', '|'].contains(&pcb[y - 1][x]) {
                            if y < pcb.len() - 1 && ['J', 'L', '|'].contains(&pcb[y + 1][x]) {
                                pcb.get_mut(y).unwrap()[x] = '|';
                                change = true;
                            } else if x < pcb[y].len() - 1
                                && ['J', '7', '-'].contains(&pcb[y][x + 1])
                            {
                                pcb.get_mut(y).unwrap()[x] = 'L';
                                change = true;
                            }
                        } else if y < pcb.len() - 1 && ['J', 'L', '|'].contains(&pcb[y + 1][x]) {
                            if x < pcb[y].len() - 1 && ['J', '7', '-'].contains(&pcb[y][x + 1]) {
                                pcb.get_mut(y).unwrap()[x] = 'F';
                                change = true;
                            }
                        }
                    }
                    _ => (),
                }
            }
        }
    }
}

fn challenge_one(data: Vec<String>) -> i64 {
    let mut pcb: Vec<Vec<char>> = Vec::with_capacity(data.len());
    for line in data {
        let line_chars = line.chars().collect::<Vec<char>>();
        pcb.push(line_chars);
    }

    max_solve(&mut pcb);
    // for i in &pcb {
    //     println!("{}", i.clone().iter().collect::<String>());
    // }
    let mut cost = 0;
    for y in 0..pcb.len() {
        for x in 0..pcb[y].len() {
            let score = match pcb[y][x] {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            };
            cost += score * ((1 + y + 1000 * x) as i64);
        }
    }

    cost
}

fn other_end(tile: char, x: usize, y: usize, prev: (usize, usize)) -> Option<(usize, usize)> {
    let mut options = Vec::new();
    match tile {
        '|' => {
            options.push((x, y - 1));
            options.push((x, y + 1));
        }
        '-' => {
            options.push((x - 1, y));
            options.push((x + 1, y));
        }
        'F' => {
            options.push((x + 1, y));
            options.push((x, y + 1));
        }
        '7' => {
            options.push((x - 1, y));
            options.push((x, y + 1));
        }
        'L' => {
            options.push((x, y - 1));
            options.push((x + 1, y));
        }
        'J' => {
            options.push((x, y - 1));
            options.push((x - 1, y));
        }
        _ => return None,
    }
    let mut idx = 0;
    for i in 0..options.len() {
        if options[i] == prev {
            idx = i;
        }
    }
    options.remove(idx);
    Some(options[0])
}

fn valid_pcb(pcb: &Vec<Vec<char>>) -> bool {
    let (mut x, mut y) = (0, 0);
    let (mut prev_x, mut prev_y) = (0, 0);
    let area = pcb.len() * pcb[0].len();
    let mut dist = 0;
    loop {
        let exit = match other_end(pcb[y][x], x, y, (prev_x, prev_y)) {
            Some(a) => a,
            None => return pcb[y][x] == '.',
        };
        (prev_x, prev_y) = (x, y);
        dist += 1;
        (x, y) = exit;
        if (x, y) == (0, 0) {
            return dist == area;
        }
    }
}

fn naive_solve(
    pcb: &Vec<Vec<char>>,
    x: usize,
    y: usize,
    prev: (usize, usize),
) -> Option<Vec<Vec<char>>> {
    if y == pcb.len() - 1 && x == pcb[y].len() - 1 {
        return Some(pcb.clone());
    }

    if pcb[y][x] != '.' {
        return naive_solve(
            pcb,
            (x + 1) % pcb[y].len(),
            y + (x + 1) / (pcb[y].len()),
            (x, y),
        );
    }

    let mut options = HashSet::from(['|', '-', 'F', '7', 'J', 'L']);
    let mut pcb = pcb.clone();

    if x == 0 || ['#', 'J', '7', '|'].contains(&pcb[y][x - 1]) {
        options.remove(&'-');
        options.remove(&'J');
        options.remove(&'7');
    }
    if x == pcb[y].len() - 1 || ['#', 'L', 'F', '|'].contains(&pcb[y][x + 1]) {
        options.remove(&'-');
        options.remove(&'L');
        options.remove(&'F');
    }
    if y == 0 || ['#', 'J', 'L', '-'].contains(&pcb[y - 1][x]) {
        options.remove(&'|');
        options.remove(&'J');
        options.remove(&'L');
    }
    if y == pcb.len() - 1 || ['#', '7', 'F', '-'].contains(&pcb[y + 1][x]) {
        options.remove(&'|');
        options.remove(&'7');
        options.remove(&'F');
    }

    if options.is_empty() {
        println!("No options: {x}, {y}");
        return None;
    }

    for opt in options {
        *pcb.get_mut(y).unwrap().get_mut(x).unwrap() = opt;
        max_solve(&mut pcb);
        if !valid_pcb(&pcb) {
            continue;
        }
        let (ax, ay) = match other_end(opt, x, y, prev) {
            Some(a) => a,
            None => continue,
        };
        if let Some(a) = naive_solve(&pcb, ax, ay, (x, y)) {
            return Some(a);
        }
    }

    println!("Bottomed out: {x}, {y}");
    None
}

fn challenge_two(data: Vec<String>) -> i64 {
    let mut pcb: Vec<Vec<char>> = Vec::with_capacity(data.len());
    for line in data {
        let line_chars = line.chars().collect::<Vec<char>>();
        pcb.push(line_chars);
    }

    max_solve(&mut pcb);
    // for i in &pcb {
    //     println!("{}", i.clone().iter().collect::<String>());
    // }
    pcb = naive_solve(&pcb, 0, 0, (0, 0)).unwrap();
    // for i in &pcb {
    //     println!("{}", i.clone().iter().collect::<String>());
    // }
    let mut cost = 0;
    for y in 0..pcb.len() {
        for x in 0..pcb[y].len() {
            let score = match pcb[y][x] {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            };
            cost += score * ((1 + y + 1000 * x) as i64);
        }
    }

    cost
}
