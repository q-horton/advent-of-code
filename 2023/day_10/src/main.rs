pub mod read_input;

use crate::read_input::*;
use std::collections::{HashMap, VecDeque};

fn main() {
    let input_data: Vec<String> = read_input("input.txt");
    println!("Challenge one:\r\n{}", challenge_one(input_data.clone()));
    println!("Challenge two:\r\n{}", challenge_two(input_data));
}

struct Point {
    x: usize,
    y: usize,
}

struct Node {
    coords: Point,
    connects: [Point; 2],
    parent: Box<Node>,
    dist: i64,
}

fn challenge_one(data: Vec<String>) -> i64 {
    let mut grid: Vec<Vec<char>> = Vec::with_capacity(data.len());
    for line in data {
        let converted: Vec<char> = line.chars().collect();
        grid.push(converted);
    }

    let mut start: Point = Point { x: 0, y: 0 };
    for y in 0..grid.len() {
        let mut found: bool = false;
        for x in 0..grid[y].len() {
            if grid[y][x] == 'S' {
                start = Point { x, y };
                found = true;
                break;
            }
        }
        if found {
            break;
        }
    }

    let mut frontier: VecDeque<(Point, &Point)> = VecDeque::new();
    let mut nodes: HashMap<Point, Node> = HashMap::new();
    frontier.push_back((start, &start));
    while !frontier.is_empty() {
        let (point, parent) = frontier.pop_front().unwrap();
        let val = grid[point.y][point.x];
        let mut connects: [Point; 2];
        match val {
            'S' => {
                frontier.push_back((
                    Point {
                        x: point.x - 1,
                        y: point.y,
                    },
                    &point,
                ));
                frontier.push_back((
                    Point {
                        x: point.x + 1,
                        y: point.y,
                    },
                    &point,
                ));
                frontier.push_back((
                    Point {
                        x: point.x,
                        y: point.y - 1,
                    },
                    &point,
                ));
                frontier.push_back((
                    Point {
                        x: point.x,
                        y: point.y + 1,
                    },
                    &point,
                ));
            }
            '|' => {
                frontier.push_back((
                    Point {
                        x: point.x,
                        y: point.y - 1,
                    },
                    &point,
                ));
                frontier.push_back((
                    Point {
                        x: point.x,
                        y: point.y + 1,
                    },
                    &point,
                ));
            }
            '-' => {
                frontier.push_back((
                    Point {
                        x: point.x - 1,
                        y: point.y,
                    },
                    &point,
                ));
                frontier.push_back((
                    Point {
                        x: point.x + 1,
                        y: point.y,
                    },
                    &point,
                ));
            }
            'L' => {
                frontier.push_back((
                    Point {
                        x: point.x,
                        y: point.y - 1,
                    },
                    &point,
                ));
                frontier.push_back((
                    Point {
                        x: point.x + 1,
                        y: point.y,
                    },
                    &point,
                ));
            }
            'J' => {
                frontier.push_back((
                    Point {
                        x: point.x,
                        y: point.y - 1,
                    },
                    &point,
                ));
                frontier.push_back((
                    Point {
                        x: point.x - 1,
                        y: point.y,
                    },
                    &point,
                ));
            }
            '7' => {
                frontier.push_back((
                    Point {
                        x: point.x,
                        y: point.y + 1,
                    },
                    &point,
                ));
                frontier.push_back((
                    Point {
                        x: point.x - 1,
                        y: point.y,
                    },
                    &point,
                ));
            }
            'F' => {
                frontier.push_back((
                    Point {
                        x: point.x,
                        y: point.y + 1,
                    },
                    &point,
                ));
                frontier.push_back((
                    Point {
                        x: point.x + 1,
                        y: point.y,
                    },
                    &point,
                ));
            }
            _ => (),
        };
    }

    0
}

fn challenge_two(data: Vec<String>) -> i64 {
    0
}
