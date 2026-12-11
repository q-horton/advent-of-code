pub mod read_input;

use crate::read_input::*;

fn main() {
    let input_data: Vec<String> = read_input("input.txt");
    println!("Challenge one:");
    println!("{}", challenge_one(input_data.clone()));
    println!("Challenge two:");
    println!("{}", challenge_two(input_data));
}

fn challenge_one(data: Vec<String>) -> i64 {
    let mut acc = 2026;
    for line in data {
        let items = line.split_whitespace().collect::<Vec<&str>>();
        if items.contains(&"if") {
            if items[7] == "<" {
                if acc >= items[8].parse::<i64>().unwrap() {
                    continue;
                }
            } else {
                if acc <= items[8].parse::<i64>().unwrap() {
                    continue;
                }
            }
        }
        if items.contains(&"+") {
            acc += items[4].parse::<i64>().unwrap();
        } else {
            acc = items[2].parse::<i64>().unwrap() - acc;
        }
    }
    acc
}

fn parse_instr(data: Vec<String>) -> Vec<(bool, i64, Option<(bool, i64, Option<(bool, i64)>)>)> {
    let mut instrs = Vec::new();
    for line in data {
        let items = line.split_whitespace().collect::<Vec<&str>>();
        let sign = items[3] == "-";
        let val = match sign {
            true => items[2].parse::<i64>().unwrap(),
            false => items[4].parse::<i64>().unwrap(),
        };
        if items.contains(&"if") {
            let cond = items[7] == ">";
            let cmp_val = items[8].parse::<i64>().unwrap();
            instrs.push((sign, val, Some((cond, cmp_val, None))));
        } else {
            instrs.push((sign, val, None));
        }
    }

    instrs
}

fn challenge_two(data: Vec<String>) -> i64 {
    let mut instrs = parse_instr(data);
    println!("{}\r\n{:?}", instrs.len(), instrs);
    for i in (0..(instrs.len() - 1)).rev() {
        let (a_sign, a_val, a_cnd) = instrs[i].clone();
        let (b_sign, b_val, b_cnd) = instrs[i + 1].clone();
        if a_cnd.is_some() && b_cnd.is_some() {
            continue;
        } else if let Some((cond, cmp_val, else_br)) = a_cnd {
            let new_else_br = match else_br {
                Some((e_sign, e_val)) => {
                    let new_val = b_val
                        + match b_sign {
                            true => -e_val,
                            false => e_val,
                        };
                    let new_sign = e_sign ^ b_sign;
                    Some((new_sign, new_val))
                }
                None => Some((b_sign, b_val)),
            };
            let new_val = b_val
                + match b_sign {
                    true => -a_val,
                    false => a_val,
                };
            let new_sign = a_sign ^ b_sign;
            instrs.remove(i + 1);
            instrs.remove(i);
            instrs.insert(i, (new_sign, new_val, Some((cond, cmp_val, new_else_br))));
        } else if b_cnd.is_none() {
            let new_val = b_val
                + match b_sign {
                    true => -a_val,
                    false => a_val,
                };
            let new_sign = a_sign ^ b_sign;
            instrs.remove(i + 1);
            instrs.remove(i);
            instrs.insert(i, (new_sign, new_val, None));
        }
    }
    println!("{}\r\n{:?}", instrs.len(), instrs);

    let mut acc = Vec::from([2026]);
    let mut count = 0;
    for (sign, val, cnd) in instrs.iter().rev() {
        for i in (0..acc.len()).rev() {
            if let Some((cond, cmp, else_br)) = cnd {
                let temp = match sign {
                    true => val - acc[i],
                    false => acc[i] - val,
                };
                if match *cond {
                    true => temp > *cmp,
                    false => temp < *cmp,
                } {
                    acc.push(temp);
                }
                if let Some((e_sign, e_val)) = else_br {
                    *acc.get_mut(i).unwrap() = match e_sign {
                        true => e_val - acc[i],
                        false => acc[i] - e_val,
                    };
                }
                if match *cond {
                    true => acc[i] > *cmp,
                    false => acc[i] < *cmp,
                } {
                    acc.remove(i);
                }
            } else {
                *acc.get_mut(i).unwrap() = match sign {
                    true => val - acc[i],
                    false => acc[i] - val,
                };
            }
        }
        for i in (0..acc.len()).rev() {
            if acc[0..i].contains(&acc[i]) {
                acc.remove(i);
            }
        }
        count += 1;
        println!("Completed iteration {count}/{}", instrs.len());
        println!("Current size: {}", acc.len());
    }

    acc.sort();
    println!("{:?}", acc);
    acc.len() as i64
}
