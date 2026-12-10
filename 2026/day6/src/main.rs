use std::collections::{BTreeMap, HashSet, VecDeque};
use std::error::Error;
use std::ffi::OsString;
use std::time::Instant;
use std::{env, fs};

fn get_first_arg() -> Result<OsString, Box<dyn Error>> {
    match env::args_os().nth(1) {
        None => Err(From::from("expected 1 argument, but got none")),
        Some(file_path) => Ok(file_path),
    }
}

fn complete_map(map: &mut BTreeMap<u32, Vec<u32>>, max: u32) {
    for i in 1..max {
        map.entry(i).or_default();
    }

    let edges: Vec<(u32, u32)> = map
        .iter()
        .flat_map(|(&k, v)| v.iter().map(move |&i| (k, i)))
        .collect();

    for (k, i) in edges {
        let val = map.entry(i).or_default();
        if !val.contains(&k) {
            val.push(k);
        }
    }

    map.retain(|_, v| !v.is_empty());
}

fn get_corners(map: &BTreeMap<u32, Vec<u32>>) -> Vec<u32> {
    let mut corners = Vec::new();

    for (k, v) in map.iter() {
        if v.len() == 2 {
            corners.push(*k);
        }
    }

    corners
}

fn remove_nodes(map: &mut BTreeMap<u32, Vec<u32>>, remove: &HashSet<u32>) {
    map.retain(|k, _| !remove.contains(k));
    for v in map.values_mut() {
        v.retain(|n| !remove.contains(n));
    }
}

fn get_shortest_path(
    map: &BTreeMap<u32, Vec<u32>>,
    start: u32,
    dest: u32,
    path: &mut Vec<u32>,
) -> u32 {
    let mut queue: VecDeque<u32> = VecDeque::new();
    queue.push_back(start);

    let max_node_val = map.last_key_value().map(|(k, _)| *k).unwrap() as usize + 1;

    let mut parents = vec![0; max_node_val];
    let mut visited = vec![false; max_node_val];

    while !queue.is_empty() {
        if let Some(p) = queue.pop_front() {
            if !visited[p as usize] {
                visited[p as usize] = true;
                if p == dest {
                    path.clear();
                    let mut node = p;
                    while node != 0 {
                        path.push(node);
                        node = parents[node as usize];
                    }
                    path.reverse();
                    break;
                }

                if let Some(neighbours) = map.get(&p) {
                    for n in neighbours {
                        if !visited[*n as usize] {
                            queue.push_back(*n);
                            parents[*n as usize] = p;
                        }
                    }
                }
            }
        }
    }

    path.len() as u32
}

fn get_adj_border(map: &BTreeMap<u32, Vec<u32>>, corners: &Vec<u32>) -> HashSet<u32> {
    let mut border_nodes = HashSet::new();
    let side_length = map.len().isqrt();
    let corner = corners[0];

    for c in corners.iter().skip(1) {
        let mut path = Vec::new();
        let dist = get_shortest_path(map, corner, *c, &mut path);
        if dist == side_length as u32 {
            for p in path {
                border_nodes.insert(p);
            }
        }
    }

    border_nodes
}

fn erase_border(map: &mut BTreeMap<u32, Vec<u32>>) {
    let mut border_nodes = HashSet::new();

    let mut corners = get_corners(map);

    border_nodes.extend(get_adj_border(map, &corners));

    corners.remove(0);

    border_nodes.extend(get_adj_border(map, &corners));

    corners.remove(0);

    border_nodes.extend(get_adj_border(map, &corners));

    remove_nodes(map, &border_nodes);
}

fn get_center_point(map: &BTreeMap<u32, Vec<u32>>) -> u32 {
    let mut map_copy = map.clone();

    while map_copy.len() > 1 {
        erase_border(&mut map_copy);
    }

    if let Some((cp, _v)) = map_copy.first_key_value() {
        return *cp;
    }

    0
}

fn main() -> Result<(), Box<dyn Error>> {
    let file_path = get_first_arg()?;

    let mut map: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    let mut max = 0;
    for line in fs::read_to_string(file_path)?.lines() {
        if let Some(p) = line.split("-").nth(0) {
            let pos = p.parse::<u32>()?;
            if pos > max {
                max = pos;
            }

            let mut ns = Vec::new();
            if let Some(neigh) = line.split("-").nth(1) {
                for n in neigh.split(",") {
                    let nb = n.parse::<u32>()?;
                    if nb > max {
                        max = nb;
                    }

                    ns.push(nb);
                }
            }

            map.entry(pos).or_default().extend(ns);
        }
    }

    let start = Instant::now();

    complete_map(&mut map, max);

    let cp = get_center_point(&map);

    let duration = start.elapsed();

    println!(
        "Part1: {} | {}s {}ms {}µs {}ns",
        cp,
        duration.as_secs(),
        duration.subsec_millis(),
        duration.subsec_micros() % 1000,
        duration.subsec_nanos() % 1000
    );

    let start = Instant::now();

    let duration = start.elapsed();

    println!(
        "Part2: {} | {}s {}ms {}µs {}ns",
        2,
        duration.as_secs(),
        duration.subsec_millis(),
        duration.subsec_micros() % 1000,
        duration.subsec_nanos() % 1000
    );

    Ok(())
}
