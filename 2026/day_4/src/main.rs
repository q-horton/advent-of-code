pub mod read_input;

use crate::read_input::*;

fn main() {
    let input_data: Vec<String> = read_input("input.txt");
    println!("Challenge one:\r\n{}", challenge_one(input_data.clone()));
    println!("Challenge two:\r\n{}", challenge_two(input_data));
}

fn challenge_one(data: Vec<String>) -> i64 {
    let mut count: i64 = 0;
    for line in data {
        let line_chars: Vec<char> = line.chars().collect();
        for i in 1..(line.len() + 1) {
            let mut check: Vec<char> = Vec::with_capacity(i);
            let mut works: bool = true;
            for j in 0..line.len() {
                if check.len() < i {
                    check.push(line_chars[j]);
                } else {
                    if check[j % i] == '?' {
                        check[j % i] = line_chars[j];
                    } else if line_chars[j] != '?' && check[j % i] != line_chars[j] {
                        works = false;
                        break;
                    }
                }
            }
            if works {
                count += i as i64;
                break;
            }
        }
    }
    count
}

fn challenge_two(data: Vec<String>) -> i64 {
    let mut count: i64 = 0;
    let mut barcode: Vec<char> = Vec::new();
    for line in data {
        let mut line_chars: Vec<char> = line.chars().collect();
        barcode.append(&mut line_chars);
    }
    for i in 1..(barcode.len() + 1) {
        let mut check: Vec<char> = Vec::with_capacity(i);
        let mut works: bool = true;
        for j in 0..barcode.len() {
            if check.len() < i {
                check.push(barcode[j]);
            } else {
                if check[j % i] == '?' {
                    check[j % i] = barcode[j];
                } else if barcode[j] != '?' && check[j % i] != barcode[j] {
                    works = false;
                    break;
                }
            }
        }
        if works {
            count += i as i64;
            break;
        }
    }
    count
}
