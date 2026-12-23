use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::error::Error;
use std::ffi::OsString;
use std::time::Instant;
use std::{env, fs};

use grid::{Direction, Grid, Point};

static MOVES: &'static [Direction] = &[
    Direction { x: 0, y: -1 },
    Direction { x: 1, y: 0 },
    Direction { x: 0, y: 1 },
    Direction { x: -1, y: 0 },
];

fn get_first_arg() -> Result<OsString, Box<dyn Error>> {
    match env::args_os().nth(1) {
        None => Err(From::from("expected 1 argument, but got none")),
        Some(file_path) => Ok(file_path),
    }
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Node {
    cost: usize,
    pos: Point,
}

// Custom ordering for the priority queue (min-heap based on cost)
impl Ord for Node {
    fn cmp(&self, other: &Self) -> Ordering {
        // Compare by cost (reverse for min-heap behavior)
        match other.cost.cmp(&self.cost) {
            Ordering::Equal => {
                // Tie-breaker: compare by pos (Point)
                self.pos.cmp(&other.pos)
            }
            other_order => other_order,
        }
    }
}

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct NodeBC {
    cost: usize,
    estimate: usize,
    positions: Vec<Point>,
}

// Custom ordering for the priority queue (min-heap based on cost)
impl Ord for NodeBC {
    fn cmp(&self, other: &Self) -> Ordering {
        // Compare by estimate (reverse for min-heap behavior)
        match other.estimate.cmp(&self.estimate) {
            Ordering::Equal => {
                // Tie-breaker: compare by cost (Point)
                other.cost.cmp(&self.cost)
            }
            other_order => other_order,
        }
    }
}

impl PartialOrd for NodeBC {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn check_done(region: &Grid, pos: &Vec<Point>) -> bool {
    for p in pos.iter() {
        if region[p.y][p.x] != 'S' {
            return false;
        }
    }
    true
}

fn build_dist(region: &Grid) -> Vec<Vec<usize>> {
    let mut dist = vec![vec![usize::MAX; region[0].len()]; region.len()];
    let mut queue = VecDeque::new();
    for y in 0..region.len() {
        for x in 0..region[0].len() {
            if region[y][x] == 'S' {
                dist[y][x] = 0;
                queue.push_back(Point { y: y, x: x });
            }
        }
    }

    while let Some(node) = queue.pop_front() {
        for m in MOVES.iter() {
            let np = Point {
                y: (node.y as i32 + m.y) as usize,
                x: (node.x as i32 + m.x) as usize,
            };
            if region[np.y][np.x] != '#' && dist[np.y][np.x] == usize::MAX{
                dist[np.y][np.x] = dist[node.y][node.x] + 1;
                queue.push_back(np);
            }
        }
    }

    dist
}

fn estimate_cost(positions: &Vec<Point>, dist: &Vec<Vec<usize>>) -> usize {
    positions.iter().map(|p| dist[p.y][p.x]).max().unwrap_or(0)
}

fn astar_bc(region: &Grid, starts: &Vec<Point>) -> usize {
    // robots never visit the same position so we can keep the same map
    let mut visited: HashMap<Vec<Point>, usize> = HashMap::new();
    let dist = build_dist(region);

    let mut heap: BinaryHeap<NodeBC> = BinaryHeap::new();

    heap.push(NodeBC {
        cost: 0,
        estimate: estimate_cost(starts, &dist),
        positions: starts.clone(),
    });

    visited.insert(starts.clone(), 0);

    while let Some(node) = heap.pop() {
        if check_done(region, &node.positions) {
            //we are done
            return node.cost;
        }

        if let Some(c) = visited.get(&node.positions) {
            if node.cost > *c {
                continue;
            }
        }

        let new_cost = node.cost + 1;
        for m in MOVES.iter() {
            let mut nps = Vec::new();
            let mut count = 0;
            for p in node.positions.iter() {
                let np = Point {
                    y: (p.y as i32 + m.y) as usize,
                    x: (p.x as i32 + m.x) as usize,
                };
                if region[np.y][np.x] == '.'
                    || region[np.y][np.x] == 'S'
                    || region[np.y][np.x] == '@'
                {
                    nps.push(np);
                    count += 1;
                } else {
                    //move was invalid, we stay in place
                    nps.push(*p);
                }
            }
            //check if move is invalid for everyone
            if count != 0 {
                let best = visited.get(&nps).copied().unwrap_or(usize::MAX);
                if new_cost < best {
                    visited.insert(nps.clone(), new_cost);
                    heap.push(NodeBC {
                        cost: new_cost,
                        estimate: new_cost + estimate_cost(&nps, &dist),
                        positions: nps,
                    });
                }
            }
        }
    }

    0
}

fn dijkstra(region: &Grid, start: &Point) -> usize {
    let mut visited: Vec<Vec<usize>> = vec![vec![usize::MAX; region[0].len()]; region.len()];

    let mut heap: BinaryHeap<Node> = BinaryHeap::new();

    heap.push(Node {
        cost: 0,
        pos: *start,
    });

    while let Some(node) = heap.pop() {
        if region[node.pos.y][node.pos.x] == 'S' {
            //we are done
            return node.cost;
        }

        if node.cost > visited[node.pos.y][node.pos.x] {
            // we've been here before but cheaper
            continue;
        }
        visited[node.pos.y][node.pos.x] = node.cost;

        let nbs = region.get_neighbours(&node.pos, false);
        let new_cost = node.cost + 1;
        for n in nbs {
            if region[n.y][n.x] == '.' || region[n.y][n.x] == 'S' {
                heap.push(Node {
                    cost: new_cost,
                    pos: n,
                });
            }
        }
    }

    0
}

fn get_shortest_path(region: &Grid, start: &Point) -> usize {
    dijkstra(region, start)
}

fn get_moves(region: &Grid, broadcast: bool) -> usize {
    let mut moves = 0;
    let mut starts = Vec::new();
    for y in 0..region.len() {
        for x in 0..region[0].len() {
            if region[y][x] == '@' {
                if !broadcast {
                    moves += get_shortest_path(region, &Point { y: y, x: x });
                } else {
                    starts.push(Point { y: y, x: x });
                }
            }
        }
    }
    if broadcast {
        moves = astar_bc(region, &starts);
    }

    moves
}

fn get_all_moves(regions: &Vec<Grid>, broadcast: bool) -> Vec<usize> {
    let mut moves = Vec::new();
    for r in regions.iter() {
        moves.push(get_moves(r, broadcast))
    }
    moves
}

fn main() -> Result<(), Box<dyn Error>> {
    let file_path = get_first_arg()?;

    let mut regions = Vec::new();
    let mut region = Grid::new();
    for line in fs::read_to_string(file_path)?.lines() {
        if line.len() > 0 {
            region.push(line.chars().collect());
        } else {
            regions.push(region.clone());
            region.clear();
        }
    }
    regions.push(region.clone());

    let start = Instant::now();

    let moves = get_all_moves(&regions, false);

    let duration = start.elapsed();
    println!(
        "Part1: {} | {}s {}ms {}µs {}ns",
        moves.iter().product::<usize>(),
        duration.as_secs(),
        duration.subsec_millis(),
        duration.subsec_micros() % 1000,
        duration.subsec_nanos() % 1000
    );
    let start = Instant::now();

    let moves = get_all_moves(&regions, true);

    let duration = start.elapsed();
    println!(
        "Part2: {} | {}s {}ms {}µs {}ns",
        moves.iter().product::<usize>(),
        duration.as_secs(),
        duration.subsec_millis(),
        duration.subsec_micros() % 1000,
        duration.subsec_nanos() % 1000
    );

    Ok(())
}
