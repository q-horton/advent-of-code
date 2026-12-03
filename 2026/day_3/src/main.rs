pub mod read_input;

use crate::read_input::*;

fn main() {
    let input_data: Vec<String> = read_input("input.txt");
    println!("Challenge one:\r\n{}", challenge_one(input_data.clone()));
    println!("Challenge two:\r\n{}", challenge_two(input_data));
}

enum Tiles {
    Tree,
    Ground,
}

fn make_map(data: Vec<String>) -> Vec<Vec<Tiles>> {
    let mut map: Vec<Vec<Tiles>> = Vec::with_capacity(data.len());
    for line in data {
        let mut row: Vec<Tiles> = Vec::with_capacity(line.len());
        for c in line.chars() {
            row.push(match c {
                '#' => Tiles::Tree,
                '.' => Tiles::Ground,
                _ => Tiles::Ground,
            });
        }
        map.push(row);
    }
    map
}

fn min(a: usize, b: usize) -> usize {
    match a <= b {
        true => a,
        false => b,
    }
}

fn challenge_one(data: Vec<String>) -> i64 {
    let map = make_map(data);
    let mut count: i64 = 0;
    for y in 0..map.len() {
        for x in 0..map[y].len() {
            match map[y][x] {
                Tiles::Ground => (),
                Tiles::Tree => {
                    let max_side = min(map.len() - y, map[y].len() - x);
                    for i in 1..max_side {
                        match map[y][x + i] {
                            Tiles::Ground => (),
                            Tiles::Tree => match map[y + i][x] {
                                Tiles::Ground => (),
                                Tiles::Tree => match map[y + i][x + i] {
                                    Tiles::Ground => (),
                                    Tiles::Tree => {
                                        count += 1;
                                    }
                                },
                            },
                        }
                    }
                }
            }
        }
    }
    count
}

fn challenge_two(data: Vec<String>) -> i64 {
    let map = make_map(data);
    let mut count: i64 = 0;
    for y in 0..map.len() {
        for x in 0..map[y].len() {
            match map[y][x] {
                Tiles::Ground => (),
                Tiles::Tree => {
                    let max_side = (map.len() - y) + (map[y].len() - x);
                    for i in 1..max_side {
                        let max_defl = min(i, x + 1);
                        for j in 0..max_defl {
                            if (y + i >= map.len()) || (x + i - j >= map[y].len()) {
                                continue;
                            }
                            match map[y + j][x + i - j] {
                                Tiles::Ground => (),
                                Tiles::Tree => match map[y + i - j][x - j] {
                                    Tiles::Ground => (),
                                    Tiles::Tree => match map[y + i][x + i - 2 * j] {
                                        Tiles::Ground => (),
                                        Tiles::Tree => {
                                            count += 1;
                                        }
                                    },
                                },
                            }
                        }
                    }
                }
            }
        }
    }
    count
}
