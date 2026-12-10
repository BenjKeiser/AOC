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

fn get_adj_border(
    map: &BTreeMap<u32, Vec<u32>>,
    corners: &Vec<u32>,
    edges: &mut HashSet<Vec<u32>>,
) -> HashSet<u32> {
    let mut border_nodes = HashSet::new();
    let side_length = map.len().isqrt();
    let corner = corners[0];

    for c in corners.iter().skip(1) {
        let mut path = Vec::new();
        let dist = get_shortest_path(map, corner, *c, &mut path);
        if dist == side_length as u32 {
            for p in path.iter() {
                border_nodes.insert(*p);
            }
            edges.insert(path);
        }
    }

    border_nodes
}

fn erase_border(map: &mut BTreeMap<u32, Vec<u32>>, edges: &mut HashSet<Vec<u32>>) {
    let mut border_nodes = HashSet::new();

    let mut corners = get_corners(map);

    border_nodes.extend(get_adj_border(map, &corners, edges));

    corners.remove(0);

    border_nodes.extend(get_adj_border(map, &corners, edges));

    corners.remove(0);

    border_nodes.extend(get_adj_border(map, &corners, edges));

    remove_nodes(map, &border_nodes);
}

fn get_center_point(
    map: &BTreeMap<u32, Vec<u32>>,
    edge_collection: &mut Vec<HashSet<Vec<u32>>>,
) -> u32 {
    let mut map_copy = map.clone();

    while map_copy.len() > 1 {
        let mut edges = HashSet::new();
        erase_border(&mut map_copy, &mut edges);
        edge_collection.push(edges);
    }

    if let Some((cp, _v)) = map_copy.first_key_value() {
        return *cp;
    }

    0
}

#[allow(dead_code)]
fn print_grid(grid: &Vec<Vec<u32>>) {
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            print!("{:4}", grid[y][x]);
            if x != grid[0].len() - 1 {
                print!("--");
            }
        }
        println!();
        if y != grid.len() - 1 {
            for _ in 0..grid[0].len() {
                print!("  |   ");
            }
            println!();
            for _ in 0..grid[0].len() {
                print!("  |   ");
            }
            println!();
        }
    }
}

/// Mirrors the grid left <-> right.
fn flip_horizontal(grid: &[Vec<u32>]) -> Vec<Vec<u32>> {
    grid.iter()
        .map(|row| row.iter().rev().copied().collect())
        .collect()
}

/// Mirrors the grid top <-> bottom.
#[allow(dead_code)]
fn flip_vertical(grid: &[Vec<u32>]) -> Vec<Vec<u32>> {
    grid.iter().rev().cloned().collect()
}

/// Rotates the grid 90 degrees clockwise.
fn rotate_cw(grid: &[Vec<u32>]) -> Vec<Vec<u32>> {
    let rows = grid.len();
    let cols = grid[0].len();
    (0..cols)
        .map(|x| (0..rows).rev().map(|y| grid[y][x]).collect())
        .collect()
}

/// Rotates the grid 90 degrees counter-clockwise.
#[allow(dead_code)]
fn rotate_ccw(grid: &[Vec<u32>]) -> Vec<Vec<u32>> {
    let rows = grid.len();
    let cols = grid[0].len();
    (0..cols)
        .rev()
        .map(|x| (0..rows).map(|y| grid[y][x]).collect())
        .collect()
}

/// Rotates the grid 180 degrees.
#[allow(dead_code)]
fn rotate_180(grid: &[Vec<u32>]) -> Vec<Vec<u32>> {
    flip_vertical(&flip_horizontal(grid))
}

/// Writes `path` into the grid on a straight line from `from` to `to`.
/// The path is reversed if needed so that `start_node` lands on `from`.
fn place_path(
    grid: &mut [Vec<u32>],
    path: &[u32],
    start_node: u32,
    from: (usize, usize),
    to: (usize, usize),
) {
    let mut path = path.to_vec();
    if path[0] != start_node {
        path.reverse();
    }

    let dr = (to.0 as i64 - from.0 as i64).signum();
    let dc = (to.1 as i64 - from.1 as i64).signum();

    for (i, &node) in path.iter().enumerate() {
        let r = (from.0 as i64 + dr * i as i64) as usize;
        let c = (from.1 as i64 + dc * i as i64) as usize;
        grid[r][c] = node;
    }
}

/// Builds the grid from the per-layer border paths. Layer 0 is the outer ring.
/// The orientation is arbitrary (any rotation/reflection of the grid is valid).
fn build_grid(map: &BTreeMap<u32, Vec<u32>>, edge_collection: &[HashSet<Vec<u32>>]) -> Vec<Vec<u32>> {
    let n = map.len().isqrt();
    let mut grid = vec![vec![0u32; n]; n];
    let mut placed = HashSet::new();

    let ends = |p: &Vec<u32>| (p[0], p[p.len() - 1]);
    let other_end = |p: &Vec<u32>, node: u32| if p[0] == node { p[p.len() - 1] } else { p[0] };

    for (layer, edges) in edge_collection.iter().enumerate() {
        let o = layer;
        let last = n - 1 - layer;
        let paths: Vec<&Vec<u32>> = edges.iter().collect();
        assert_eq!(paths.len(), 4, "layer {layer} should have 4 sides");

        // Choose which side is the top and which of its ends is the top-left corner.
        // Layer 0 is arbitrary; inner layers must line up with the ring outside them:
        // the inner top-left touches the outer ring cells above and to its left, and
        // the next cell along the top touches the outer cell above it.
        let candidates: Vec<(usize, u32)> = (0..4)
            .flat_map(|i| {
                let (a, b) = ends(paths[i]);
                [(i, a), (i, b)]
            })
            .collect();

        let (top, tl) = candidates
            .into_iter()
            .find(|&(i, tl)| {
                if layer == 0 {
                    return true;
                }
                let mut p = paths[i].clone();
                if p[0] != tl {
                    p.reverse();
                }
                map[&tl].contains(&grid[o - 1][o])
                    && map[&tl].contains(&grid[o][o - 1])
                    && map[&p[1]].contains(&grid[o - 1][o + 1])
            })
            .expect("no orientation lines up with the outer ring");

        let tr = other_end(paths[top], tl);
        let touches = |i: usize, node: u32| {
            let (a, b) = ends(paths[i]);
            a == node || b == node
        };

        let left = (0..4).find(|&i| i != top && touches(i, tl)).unwrap();
        let right = (0..4).find(|&i| i != top && i != left && touches(i, tr)).unwrap();
        let bottom = (0..4).find(|&i| i != top && i != left && i != right).unwrap();

        let bl = other_end(paths[left], tl);

        place_path(&mut grid, paths[top], tl, (o, o), (o, last));
        place_path(&mut grid, paths[left], tl, (o, o), (last, o));
        place_path(&mut grid, paths[right], tr, (o, last), (last, last));
        place_path(&mut grid, paths[bottom], bl, (last, o), (last, last));

        for p in &paths {
            placed.extend(p.iter().copied());
        }
    }

    // The single node not on any ring is the center.
    if n % 2 == 1 {
        if let Some(&center) = map.keys().find(|k| !placed.contains(*k)) {
            grid[n / 2][n / 2] = center;
        }
    }

    grid
}

/// Position (y, x) of `value` in the grid.
fn find_pos(grid: &[Vec<u32>], value: u32) -> Option<(i64, i64)> {
    grid.iter().enumerate().find_map(|(y, row)| {
        row.iter()
            .position(|&v| v == value)
            .map(|x| (y as i64, x as i64))
    })
}

/// All 8 orientations of the grid (4 rotations, each plain and mirrored).
fn orientations(grid: &[Vec<u32>]) -> Vec<Vec<Vec<u32>>> {
    let mut result = Vec::with_capacity(8);
    for start in [grid.to_vec(), flip_horizontal(grid)] {
        let mut g = start;
        for _ in 0..4 {
            let next = rotate_cw(&g);
            result.push(g);
            g = next;
        }
    }
    result
}

/// Returns the (y, x) coordinates of `point` in the frame where nodes 1, 2, 3
/// sit at the fixed positions below. The grid may need rotating/mirroring and
/// shifting to get there, so the result can be negative or start away from (0, 0).
/// Returns `None` if no orientation + shift puts all three anchors in place.
fn get_coordinates(
    map: &BTreeMap<u32, Vec<u32>>,
    edge_collection: &Vec<HashSet<Vec<u32>>>,
    point: u32,
) -> Option<(i64, i64)> {
    let grid = build_grid(map, edge_collection);

    // (y, x) of nodes 1, 2, 3
    let fixed_offsets: [(i64, i64); 3] = [(47, 30), (29, 59), (56, 35)];

    for g in orientations(&grid) {
        let Some(p1) = find_pos(&g, 1) else { continue };

        // shift that moves node 1 onto its fixed position
        let (dy, dx) = (fixed_offsets[0].0 - p1.0, fixed_offsets[0].1 - p1.1);

        let anchored = (2..=3).all(|n| {
            find_pos(&g, n).is_some_and(|(y, x)| (y + dy, x + dx) == fixed_offsets[n as usize - 1])
        });

        if anchored {
            let (y, x) = find_pos(&g, point)?;
            return Some((y + dy, x + dx));
        }
    }

    None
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

    let mut edge_collection = Vec::new();
    let cp = get_center_point(&map, &mut edge_collection);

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

    let coordinates = get_coordinates(&map, &edge_collection, 2026);

    let duration = start.elapsed();

    println!(
        "Part2: {:?} | {}s {}ms {}µs {}ns",
        coordinates,
        duration.as_secs(),
        duration.subsec_millis(),
        duration.subsec_micros() % 1000,
        duration.subsec_nanos() % 1000
    );

    Ok(())
}
