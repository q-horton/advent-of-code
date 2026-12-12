pub mod read_input;

use crate::read_input::*;

fn main() {
    let input_data: Vec<String> = read_input("input.txt");
    println!("Challenge one:");
    println!("{}", challenge_one(input_data.clone()));
    println!("Challenge two:");
    println!("{}", challenge_two(input_data));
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

fn challenge_one(data: Vec<String>) -> i64 {
    let mut acc = 2026;
    let instrs = parse_instr(data);
    for (sign, val, cnd) in instrs {
        if let Some((cond, cmp, _)) = cnd {
            if match cond {
                true => acc <= cmp,
                false => acc >= cmp,
            } {
                continue;
            }
        }
        acc = match sign {
            true => val - acc,
            false => acc + val,
        };
    }
    acc
}

fn challenge_two(data: Vec<String>) -> i64 {
    let mut instrs = parse_instr(data);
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

    let mut acc = Vec::from([(2026, 2026)]);
    let mut count = 0;
    for (sign, val, cnd) in instrs.iter().rev() {
        for i in (0..acc.len()).rev() {
            if let Some((cond, cmp, else_br)) = cnd {
                let temp = match sign {
                    true => (val - acc[i].1, val - acc[i].0),
                    false => (acc[i].0 - val, acc[i].1 - val),
                };
                if match *cond {
                    true => temp.0 > *cmp,
                    false => temp.1 < *cmp,
                } {
                    acc.push(temp);
                } else if *cond && temp.1 > *cmp {
                    acc.push((*cmp + 1, temp.1));
                } else if !*cond && temp.0 < *cmp {
                    acc.push((temp.0, *cmp - 1));
                }
                if let Some((e_sign, e_val)) = else_br {
                    *acc.get_mut(i).unwrap() = match e_sign {
                        true => (e_val - acc[i].1, e_val - acc[i].0),
                        false => (acc[i].0 - e_val, acc[i].1 - e_val),
                    };
                }
                if match *cond {
                    true => acc[i].0 > *cmp,
                    false => acc[i].1 < *cmp,
                } {
                    acc.remove(i);
                } else if *cond && acc[i].1 > *cmp {
                    *acc.get_mut(i).unwrap() = (acc[i].0, *cmp);
                } else if !*cond && acc[i].0 < *cmp {
                    *acc.get_mut(i).unwrap() = (*cmp, acc[i].1);
                }
            } else {
                *acc.get_mut(i).unwrap() = match sign {
                    true => (val - acc[i].1, val - acc[i].0),
                    false => (acc[i].0 - val, acc[i].1 - val),
                };
            }
        }
        for i in (0..(acc.len() - 1)).rev() {
            for j in ((i + 1)..acc.len()).rev() {
                if (acc[i].0 <= acc[j].0 && acc[j].0 <= acc[i].1) || (acc[i].1 == acc[j].0 - 1) {
                    *acc.get_mut(i).unwrap() = (
                        acc[i].0,
                        match acc[i].1 >= acc[j].1 {
                            true => acc[i].1,
                            false => acc[j].1,
                        },
                    );
                    acc.remove(j);
                } else if (acc[j].0 <= acc[i].0 && acc[i].0 <= acc[j].1)
                    || (acc[j].1 == acc[i].0 - 1)
                {
                    *acc.get_mut(i).unwrap() = (
                        acc[j].0,
                        match acc[i].1 >= acc[j].1 {
                            true => acc[i].1,
                            false => acc[j].1,
                        },
                    );
                    acc.remove(j);
                }
            }
        }
        count += 1;
        println!(
            "Completed iteration {count}/{} ({} pools)",
            instrs.len(),
            acc.len()
        );
    }

    let mut score = 0;
    for i in acc {
        score += i.1 - i.0 + 1;
    }
    score
}
