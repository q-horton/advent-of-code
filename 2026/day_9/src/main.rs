pub mod read_input;

use std::{
    collections::{HashMap, HashSet, VecDeque},
    io,
    sync::Arc,
};
use tokio;

use crate::read_input::*;

#[tokio::main]
async fn main() -> io::Result<()> {
    let input_data: Vec<String> = read_input("input.txt");
    println!("Challenge one:");
    println!("{}", challenge_one(input_data.clone()));
    println!("Challenge two:");
    println!("{}", challenge_two(input_data).await);

    Ok(())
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

fn adj_ends(tile: char, x: usize, y: usize, max_x: usize, max_y: usize) -> Vec<(usize, usize)> {
    let mut options = Vec::new();
    match tile {
        '|' => {
            if y > 0 {
                options.push((x, y - 1));
            }
            if y < max_y {
                options.push((x, y + 1));
            }
        }
        '-' => {
            if x > 0 {
                options.push((x - 1, y));
            }
            if x < max_x {
                options.push((x + 1, y));
            }
        }
        'F' => {
            if x < max_x {
                options.push((x + 1, y));
            }
            if y < max_y {
                options.push((x, y + 1));
            }
        }
        '7' => {
            if x > 0 {
                options.push((x - 1, y));
            }
            if y < max_y {
                options.push((x, y + 1));
            }
        }
        'L' => {
            if y > 0 {
                options.push((x, y - 1));
            }
            if x < max_x {
                options.push((x + 1, y));
            }
        }
        'J' => {
            if y > 0 {
                options.push((x, y - 1));
            }
            if x > 0 {
                options.push((x - 1, y));
            }
        }
        '.' => {
            if y > 0 {
                options.push((x, y - 1));
            }
            if y < max_y {
                options.push((x, y + 1));
            }
            if x > 0 {
                options.push((x - 1, y));
            }
            if x < max_x {
                options.push((x + 1, y));
            }
        }
        _ => (),
    }
    options
}

async fn challenge_two(data: Vec<String>) -> i64 {
    let mut pcb: Vec<Vec<char>> = Vec::with_capacity(data.len());
    for line in data {
        let line_chars = line.chars().collect::<Vec<char>>();
        pcb.push(line_chars);
    }

    max_solve(&mut pcb);
    // for i in &pcb {
    //     println!("{}", i.clone().iter().collect::<String>());
    // }

    let mut graph: HashMap<(usize, usize), Vec<(usize, usize)>> =
        HashMap::with_capacity(pcb.len() * pcb[0].len());

    let mut change = true;
    while change {
        change = false;

        for y in 0..pcb.len() {
            for x in 0..pcb[y].len() {
                let adj = adj_ends(pcb[y][x], x, y, pcb[y].len() - 1, pcb.len() - 1);
                if !adj.is_empty() {
                    graph.insert((x, y), adj);
                }
            }
        }
        let old_graph = graph.clone();
        for i in old_graph.keys() {
            for j in (0..old_graph[i].len()).rev() {
                if !old_graph.contains_key(&old_graph[i][j])
                    || !old_graph[&old_graph[i][j]].contains(i)
                {
                    graph.get_mut(i).unwrap().remove(j);
                }
            }
        }
        for i in &pcb {
            println!("{}", i.iter().collect::<String>());
        }
        // println!("{:?}", graph);
        let old_graph = graph.clone();
        for i in old_graph.keys() {
            let (x, y) = *i;
            if pcb[y][x] == '.' {
                continue;
            }
            let adj = graph[i].clone();
            let mut surrounded = true;
            for (jx, jy) in &adj {
                if pcb[*jy][*jx] == '.' {
                    surrounded = false;
                }
            }
            if !surrounded {
                continue;
            }
            for j in 0..adj.len() {
                if let Some(a) = graph[&adj[j]].iter().position(|&b| b == *i) {
                    *graph.get_mut(&adj[j]).unwrap().get_mut(a).unwrap() = adj[1 - j];
                }
            }
            graph.remove(i);
        }
        // println!("{:?}", graph);

        let mut groups: Vec<Vec<(usize, usize)>> = Vec::new();
        let mut explored: HashSet<(usize, usize)> = HashSet::new();
        let mut frontier: VecDeque<(usize, usize)> = VecDeque::new();
        for y in 0..pcb.len() {
            for x in 0..pcb[y].len() {
                if pcb[y][x] == '.' && !explored.contains(&(x, y)) {
                    let mut curr_group = Vec::new();
                    frontier.push_back((x, y));
                    while !frontier.is_empty() {
                        let (mx, my) = frontier.pop_front().unwrap();
                        curr_group.push((mx, my));
                        explored.insert((mx, my));
                        if mx > 0
                            && pcb[my][mx - 1] == '.'
                            && !curr_group.contains(&(mx - 1, my))
                            && !frontier.contains(&(mx - 1, my))
                        {
                            frontier.push_back((mx - 1, my));
                        }
                        if mx < pcb[my].len() - 1
                            && pcb[my][mx + 1] == '.'
                            && !curr_group.contains(&(mx + 1, my))
                            && !frontier.contains(&(mx + 1, my))
                        {
                            frontier.push_back((mx + 1, my));
                        }
                        if my > 0
                            && pcb[my - 1][mx] == '.'
                            && !curr_group.contains(&(mx, my - 1))
                            && !frontier.contains(&(mx, my - 1))
                        {
                            frontier.push_back((mx, my - 1));
                        }
                        if my < pcb.len() - 1
                            && pcb[my + 1][mx] == '.'
                            && !curr_group.contains(&(mx, my + 1))
                            && !frontier.contains(&(mx, my + 1))
                        {
                            frontier.push_back((mx, my + 1));
                        }
                    }
                    groups.push(curr_group);
                }
            }
        }
        println!("=====");
        for i in &groups {
            println!("{:?}", i);
        }
        println!("=====");

        let mut edges: Vec<Vec<(usize, usize)>> = Vec::new();
        let mut edges_ex: Vec<Vec<(usize, usize)>> = Vec::new();
        let mut connects_to: Vec<Vec<usize>> = Vec::new();
        for i in &groups {
            let mut medge: Vec<(usize, usize)> = Vec::new();
            let mut medge_ex: Vec<(usize, usize)> = Vec::new();
            let mut mconnects: Vec<usize> = Vec::new();
            for j in i {
                for adj in &graph[j] {
                    if !i.contains(adj) && !medge.contains(adj) {
                        medge.push(adj.clone());
                    }
                }
            }
            for j in (0..medge.len()).rev() {
                let mut explored: HashSet<(usize, usize)> = HashSet::new();
                let mut frontier: VecDeque<(usize, usize)> = VecDeque::new();
                frontier.push_back(medge[j]);
                let mut external = false;
                while !frontier.is_empty() {
                    let node = frontier.pop_front().unwrap();
                    if pcb[node.1][node.0] == '.' && !i.contains(&node) {
                        for k in 0..groups.len() {
                            if groups[k].contains(&node) {
                                mconnects.push(k);
                            }
                        }
                        external = true;
                        break;
                    }
                    for k in &graph[&node] {
                        if !explored.contains(k)
                            && !frontier.contains(k)
                            && !medge.contains(k)
                            && !i.contains(k)
                        {
                            frontier.push_back(k.clone());
                        }
                    }
                    explored.insert(node);
                }
                if external {
                    medge_ex.push(medge.remove(j));
                }
            }
            edges.push(medge);
            edges_ex.push(medge_ex);
            connects_to.push(mconnects);
        }
        for i in &edges {
            println!("{:?}", i);
        }
        println!("=====");
        for i in &edges_ex {
            println!("{:?}", i);
        }
        println!("=====");
        for i in &connects_to {
            println!("{:?}", i);
        }
        println!("=====");

        for i in (0..groups.len()).rev() {
            if edges_ex[i].len() > 2 {
                let mut max_partner = 0;
                let mut count = 0;
                for j in 0..connects_to[i].len() {
                    if connects_to[i][j] == max_partner {
                        count += 1;
                    } else if count == 0 {
                        max_partner = connects_to[i][j];
                        count = 1;
                    } else {
                        count -= 1;
                    }
                }
                if (connects_to[i].len() - count) / 2 <= 1 {
                    let mut group_elems = groups[i].clone();
                    // for j in (0..group_elems.len()).rev() {
                    //     if groups[max_partner].contains(&group_elems[j]) {
                    //         group_elems.remove(j);
                    //     }
                    // }
                    groups
                        .get_mut(max_partner)
                        .unwrap()
                        .append(&mut group_elems);
                    groups.remove(i);
                    let mut edge_elems = edges[i].clone();
                    for j in (0..edge_elems.len()).rev() {
                        if edges[max_partner].contains(&edge_elems[j]) {
                            edge_elems.remove(j);
                        }
                    }
                    let mut new_edge_ex = Vec::new();
                    let mut new_connects = Vec::new();
                    for j in 0..connects_to[i].len() {
                        if connects_to[i][j] != max_partner {
                            new_edge_ex.push(edges_ex[i][j]);
                            new_connects.push(connects_to[i][j]);
                        } else {
                            edge_elems.push(edges_ex[i][j]);
                        }
                    }
                    for j in 0..connects_to[max_partner].len() {
                        if connects_to[max_partner][j] != i {
                            new_edge_ex.push(edges_ex[max_partner][j]);
                            new_connects.push(connects_to[max_partner][j]);
                        } else {
                            edge_elems.push(edges_ex[max_partner][j]);
                        }
                    }
                    edges.get_mut(max_partner).unwrap().append(&mut edge_elems);
                    edges.remove(i);
                    *edges_ex.get_mut(max_partner).unwrap() = new_edge_ex;
                    edges_ex.remove(i);
                    *connects_to.get_mut(max_partner).unwrap() = new_connects;
                    connects_to.remove(i);
                    for j in 0..connects_to.len() {
                        for k in 0..connects_to[j].len() {
                            if connects_to[j][k] == i {
                                *connects_to.get_mut(j).unwrap().get_mut(k).unwrap() = max_partner;
                            } else if connects_to[j][k] > i {
                                *connects_to.get_mut(j).unwrap().get_mut(k).unwrap() -= 1;
                            }
                        }
                    }
                }
            }
        }
        println!("=====");
        for i in &groups {
            println!("{:?}", i);
        }
        println!("=====");
        for i in &edges {
            println!("{:?}", i);
        }
        println!("=====");
        for i in &edges_ex {
            println!("{:?}", i);
        }
        println!("=====");
        for i in &connects_to {
            println!("{:?}", i);
        }
        println!("=====");

        let graph_ref = Arc::new(graph.clone());
        let mut w_groups = Vec::with_capacity(groups.len());
        let mut w_edges = Vec::with_capacity(edges.len());
        let mut w_edges_ex = Vec::with_capacity(edges_ex.len());
        for i in 0..groups.len() {
            w_groups.push(Arc::new(groups[i].clone()));
            w_edges.push(Arc::new(edges[i].clone()));
            w_edges_ex.push(Arc::new(edges_ex[i].clone()));
        }
        let mut handles: Vec<_> = (0..groups.len())
            .map(|i| {
                let graph = Arc::clone(&graph_ref);
                let group = Arc::clone(&w_groups[i]);
                let edge = Arc::clone(&w_edges[i]);
                let edge_ex = Arc::clone(&w_edges_ex[i]);
                tokio::spawn(async move {
                    if edge_ex.len() != 2 {
                        println!("Path {i} not eligible");
                        return None;
                    }
                    let mut subset = HashSet::new();
                    let total_length = group.len() + edge.len() + edge_ex.len();
                    let mut indices = HashMap::with_capacity(total_length);
                    for j in group.iter() {
                        subset.insert(j.clone());
                        indices.insert(j.clone(), 0);
                    }
                    for j in edge.iter() {
                        subset.insert(j.clone());
                        indices.insert(j.clone(), 0);
                    }
                    for j in edge_ex.iter() {
                        subset.insert(j.clone());
                        indices.insert(j.clone(), 0);
                    }
                    let mut path = Vec::with_capacity(total_length);
                    path.push(edge_ex[0]);
                    let mut first_elem = edge_ex[0];
                    for j in &graph[&edge_ex[0]] {
                        if group.contains(&j) {
                            first_elem = j.clone();
                        }
                    }
                    path.push(first_elem);
                    loop {
                        // if i == 5 && path.len() > 30 {
                        //     println!("{:?}", path);
                        // }
                        let last_node = match path.last() {
                            Some(a) => a,
                            None => {
                                println!("Node {i} ran out of path");
                                return None;
                            }
                        }
                        .clone();
                        if indices[&last_node] >= graph[&last_node].len() {
                            path.pop();
                            *indices.get_mut(&last_node).unwrap() = 0;
                        } else {
                            let mut next_node = graph[&last_node][indices[&last_node]];
                            *indices.get_mut(&last_node).unwrap() += 1;
                            while (path.contains(&next_node) || !subset.contains(&next_node))
                                && indices[&last_node] < graph[&last_node].len()
                            {
                                next_node = graph[&last_node][indices[&last_node]];
                                if path.len() == subset.len() && next_node == edge_ex[1] {
                                    break;
                                }
                                *indices.get_mut(&last_node).unwrap() += 1;
                            }
                            if path.len() >= subset.len() - 1 && next_node == edge_ex[1] {
                                path.push(next_node);
                                break;
                            }
                            if path.contains(&next_node) || !subset.contains(&next_node) {
                                continue;
                            }
                            path.push(next_node);
                        }
                    }
                    println!("Path {i} found");
                    Some(path)
                })
            })
            .collect();
        while !handles.is_empty() {
            for i in (0..handles.len()).rev() {
                if !handles[i].is_finished() {
                    continue;
                }
                let handle = handles.remove(i);
                if let Some(path) = handle.await.unwrap() {
                    change = true;
                    println!("{:?}", path);
                    for j in 1..(path.len() - 1) {
                        let (x, y) = path[j];
                        if pcb[y][x] != '.' {
                            continue;
                        }
                        let (prev_x, prev_y) = path[j - 1];
                        let (next_x, next_y) = path[j + 1];
                        *pcb.get_mut(y).unwrap().get_mut(x).unwrap() = match (
                            x as i16 - prev_x as i16,
                            y as i16 - prev_y as i16,
                            next_x as i16 - x as i16,
                            next_y as i16 - y as i16,
                        ) {
                            (1, 0, 1, 0) | (-1, 0, -1, 0) => '-',
                            (0, 1, 0, 1) | (0, -1, 0, -1) => '|',
                            (0, -1, 1, 0) | (-1, 0, 0, 1) => 'F',
                            (1, 0, 0, 1) | (0, -1, -1, 0) => '7',
                            (0, 1, 1, 0) | (-1, 0, 0, -1) => 'L',
                            (1, 0, 0, -1) | (0, 1, -1, 0) => 'J',
                            _ => '.',
                        };
                    }

                    for i in &pcb {
                        println!("{}", i.clone().iter().collect::<String>());
                    }
                }
            }
        }
        for i in &pcb {
            println!("{}", i.clone().iter().collect::<String>());
        }
        if change {
            graph = HashMap::with_capacity(pcb.len() * pcb[0].len());
        }
    }

    // // Rejig after small solves
    // let mut graph: HashMap<(usize, usize), Vec<(usize, usize)>> =
    //     HashMap::with_capacity(pcb.len() * pcb[0].len());

    // for y in 0..pcb.len() {
    //     for x in 0..pcb[y].len() {
    //         let adj = adj_ends(pcb[y][x], x, y, pcb[y].len() - 1, pcb.len() - 1);
    //         if !adj.is_empty() {
    //             graph.insert((x, y), adj);
    //         }
    //     }
    // }
    // let old_graph = graph.clone();
    // for i in old_graph.keys() {
    //     for j in (0..old_graph[i].len()).rev() {
    //         if !old_graph.contains_key(&old_graph[i][j]) || !old_graph[&old_graph[i][j]].contains(i)
    //         {
    //             graph.get_mut(i).unwrap().remove(j);
    //         }
    //     }
    // }

    // let old_graph = graph.clone();
    // for i in old_graph.keys() {
    //     let (x, y) = *i;
    //     if pcb[y][x] == '.' {
    //         continue;
    //     }
    //     let adj = graph[i].clone();
    //     let mut surrounded = true;
    //     for (jx, jy) in &adj {
    //         if pcb[*jy][*jx] == '.' {
    //             surrounded = false;
    //         }
    //     }
    //     if !surrounded {
    //         continue;
    //     }
    //     for j in 0..adj.len() {
    //         if let Some(a) = graph[&adj[j]].iter().position(|&b| b == *i) {
    //             *graph.get_mut(&adj[j]).unwrap().get_mut(a).unwrap() = adj[1 - j];
    //         }
    //     }
    //     graph.remove(i);
    // }

    if !graph.is_empty() {
        println!("Needs final solve");
        let first_elem = graph.keys().collect::<Vec<&(usize, usize)>>()[0];
        let mut path = Vec::with_capacity(graph.len());
        let mut indices = HashMap::with_capacity(graph.len());
        for i in graph.keys() {
            indices.insert(i.clone(), 0);
        }
        path.push(*first_elem);
        loop {
            // println!("{:?}", path);
            let last_node = path.last().unwrap().clone();
            if indices[&last_node] >= graph[&last_node].len() {
                path.pop();
                *indices.get_mut(&last_node).unwrap() = 0;
                // let prev = path.last();
                // match prev {
                //     Some(a) => *indices.get_mut(a).unwrap() += 1,
                //     None => break,
                // };
            } else {
                let mut next_node = graph[&last_node][indices[&last_node]];
                *indices.get_mut(&last_node).unwrap() += 1;
                while path.contains(&next_node) && indices[&last_node] < graph[&last_node].len() {
                    next_node = graph[&last_node][indices[&last_node]];
                    if path.len() == graph.len() && next_node == path[0] {
                        break;
                    }
                    *indices.get_mut(&last_node).unwrap() += 1;
                }
                if path.len() == graph.len() && next_node == path[0] {
                    break;
                }
                if path.contains(&next_node) {
                    continue;
                }
                path.push(next_node);
            }
        }
        println!("{:?}", path);

        for i in 0..path.len() {
            let (x, y) = path[i];
            if pcb[y][x] != '.' {
                continue;
            }
            let (prev_x, prev_y) = path[(i + path.len() - 1) % path.len()];
            let (next_x, next_y) = path[(i + 1) % path.len()];
            *pcb.get_mut(y).unwrap().get_mut(x).unwrap() = match (
                x as i16 - prev_x as i16,
                y as i16 - prev_y as i16,
                next_x as i16 - x as i16,
                next_y as i16 - y as i16,
            ) {
                (1, 0, 1, 0) | (-1, 0, -1, 0) => '-',
                (0, 1, 0, 1) | (0, -1, 0, -1) => '|',
                (0, -1, 1, 0) | (-1, 0, 0, 1) => 'F',
                (1, 0, 0, 1) | (0, -1, -1, 0) => '7',
                (0, 1, 1, 0) | (-1, 0, 0, -1) => 'L',
                (1, 0, 0, -1) | (0, 1, -1, 0) => 'J',
                _ => '.',
            };
        }
    }

    for i in &pcb {
        println!("{}", i.clone().iter().collect::<String>());
    }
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
