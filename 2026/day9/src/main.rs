use std::collections::BTreeSet;
use std::error::Error;
use std::ffi::OsString;
use std::time::Instant;
use std::{env, fs};

use grid::{Direction, Grid, Point};

fn get_first_arg() -> Result<OsString, Box<dyn Error>> {
    match env::args_os().nth(1) {
        None => Err(From::from("expected 1 argument, but got none")),
        Some(file_path) => Ok(file_path),
    }
}

fn get_base_time(c: &char) -> usize {
    match c {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => 0,
    }
}

fn get_print_time(mb: &Grid) -> usize {
    let mut time = 0;
    for y in 0..mb.len() {
        for x in 0..mb[0].len() {
            time += get_base_time(&mb[y][x]) * (1 + y + x * 1000);
        }
    }
    time
}

fn connects_left(mb: &Grid, y: usize, x: usize) -> bool {
    if mb.is_move_valid(&Point { x: x, y: y }, &Direction { y: 0, x: -1 }) {
        if mb[y][x - 1] == '-' || mb[y][x - 1] == 'L' || mb[y][x - 1] == 'F' {
            return true;
        }
    }

    false
}

fn connects_right(mb: &Grid, y: usize, x: usize) -> bool {
    if mb.is_move_valid(&Point { x: x, y: y }, &Direction { y: 0, x: 1 }) {
        if mb[y][x + 1] == '-' || mb[y][x + 1] == '7' || mb[y][x + 1] == 'J' {
            return true;
        }
    }

    false
}

fn connects_top(mb: &Grid, y: usize, x: usize) -> bool {
    if mb.is_move_valid(&Point { x: x, y: y }, &Direction { y: -1, x: 0 }) {
        if mb[y - 1][x] == '|' || mb[y - 1][x] == '7' || mb[y - 1][x] == 'F' {
            return true;
        }
    }

    false
}

fn connects_bot(mb: &Grid, y: usize, x: usize) -> bool {
    if mb.is_move_valid(&Point { x: x, y: y }, &Direction { y: 1, x: 0 }) {
        if mb[y + 1][x] == '|' || mb[y + 1][x] == 'L' || mb[y + 1][x] == 'J' {
            return true;
        }
    }

    false
}

fn blocks_left(mb: &Grid, y: usize, x: usize) -> bool {
    if mb.is_move_valid(&Point { x: x, y: y }, &Direction { y: 0, x: -1 }) {
        if mb[y][x - 1] == '#' || mb[y][x - 1] == '7' || mb[y][x - 1] == 'J' || mb[y][x - 1] == '|'
        {
            return true;
        } else {
            return false;
        }
    }

    true
}

fn blocks_right(mb: &Grid, y: usize, x: usize) -> bool {
    if mb.is_move_valid(&Point { x: x, y: y }, &Direction { y: 0, x: 1 }) {
        if mb[y][x + 1] == '#' || mb[y][x + 1] == 'F' || mb[y][x + 1] == 'L' || mb[y][x + 1] == '|'
        {
            return true;
        } else {
            return false;
        }
    }

    true
}

fn blocks_top(mb: &Grid, y: usize, x: usize) -> bool {
    if mb.is_move_valid(&Point { x: x, y: y }, &Direction { y: -1, x: 0 }) {
        if mb[y - 1][x] == '#' || mb[y - 1][x] == 'L' || mb[y - 1][x] == 'J' || mb[y - 1][x] == '-'
        {
            return true;
        } else {
            return false;
        }
    }

    true
}

fn blocks_bot(mb: &Grid, y: usize, x: usize) -> bool {
    if mb.is_move_valid(&Point { x: x, y: y }, &Direction { y: 1, x: 0 }) {
        if mb[y + 1][x] == '#' || mb[y + 1][x] == '7' || mb[y + 1][x] == 'F' || mb[y + 1][x] == '-'
        {
            return true;
        } else {
            return false;
        }
    }

    true
}

fn is_dot(mb: &Grid, pos: &Point, dir: &Direction) -> bool {
    if mb.is_move_valid(pos, dir) {
        if mb[(pos.y as i32 + dir.y) as usize][(pos.x as i32 + dir.x) as usize] == '.' {
            return true;
        }
    }
    false
}

fn get_corner(mb: &mut Grid, y: usize, x: usize) -> bool {
    if mb[y][x] == '.' {
        let pos = Point { x: x, y: y };
        let nbs = mb.get_neighbours(&pos, false);
        if nbs.len() == 2 {
            //corner point
            if y == 0 && x == 0 {
                mb[y][x] = 'F';
                return true;
            } else if y == mb.len() - 1 && x == 0 {
                mb[y][x] = 'L';
                return true;
            } else if y == 0 && x == mb[0].len() - 1 {
                mb[y][x] = '7';
                return true;
            } else {
                mb[y][x] = 'J';
                return true;
            }
        } else if nbs.len() == 3 {
            //boundary point
            if y == 0 {
                if blocks_left(mb, y, x) || (connects_right(mb, y, x) && connects_bot(mb, y, x)) {
                    mb[y][x] = 'F';
                    return true;
                }
                if blocks_right(mb, y, x) || (connects_left(mb, y, x) && connects_bot(mb, y, x)) {
                    mb[y][x] = '7';
                    return true;
                }
            } else if y == mb.len() - 1 {
                if blocks_left(mb, y, x) || (connects_right(mb, y, x) && connects_top(mb, y, x)) {
                    mb[y][x] = 'L';
                    return true;
                }
                if blocks_right(mb, y, x) || (connects_left(mb, y, x) && connects_top(mb, y, x)) {
                    mb[y][x] = 'J';
                    return true;
                }
            } else if x == 0 {
                if blocks_top(mb, y, x) || (connects_right(mb, y, x) && connects_bot(mb, y, x)) {
                    mb[y][x] = 'F';
                    return true;
                }
                if blocks_bot(mb, y, x) || (connects_right(mb, y, x) && connects_top(mb, y, x)) {
                    mb[y][x] = 'L';
                    return true;
                }
            } else {
                if blocks_top(mb, y, x) || (connects_left(mb, y, x) && connects_bot(mb, y, x)) {
                    mb[y][x] = '7';
                    return true;
                }
                if blocks_bot(mb, y, x) || (connects_left(mb, y, x) && connects_top(mb, y, x)) {
                    mb[y][x] = 'J';
                    return true;
                }
            }
        } else {
            if (connects_left(mb, y, x) && connects_top(mb, y, x))
                || (blocks_bot(mb, y, x) && blocks_right(mb, y, x))
            {
                mb[y][x] = 'J';
                return true;
            } else if (connects_right(mb, y, x) && connects_top(mb, y, x))
                || (blocks_bot(mb, y, x) && blocks_left(mb, y, x))
            {
                mb[y][x] = 'L';
                return true;
            } else if (connects_left(mb, y, x) && connects_bot(mb, y, x))
                || (blocks_top(mb, y, x) && blocks_right(mb, y, x))
            {
                mb[y][x] = '7';
                return true;
            } else if (connects_right(mb, y, x) && connects_bot(mb, y, x))
                || (blocks_top(mb, y, x) && blocks_left(mb, y, x))
            {
                mb[y][x] = 'F';
                return true;
            }
        }
    }
    false
}

fn get_corners(mb: &mut Grid) -> bool {
    let mut ret = false;
    for y in 0..mb.len() {
        for x in 0..mb[0].len() {
            if get_corner(mb, y, x) {
                ret = true;
            }
        }
    }
    ret
}

fn get_connection(mb: &mut Grid, y: usize, x: usize) -> bool {
    if mb[y][x] == '.' {
        if (connects_left(mb, y, x) && connects_right(mb, y, x))
            || (blocks_top(mb, y, x) && blocks_bot(mb, y, x))
        {
            mb[y][x] = '-';
            return true;
        }
        if connects_top(mb, y, x) && connects_bot(mb, y, x)
            || (blocks_left(mb, y, x) && blocks_right(mb, y, x))
        {
            mb[y][x] = '|';
            return true;
        }
    }
    false
}

fn get_connections(mb: &mut Grid) -> bool {
    let mut ret = false;
    for y in 0..mb.len() {
        for x in 0..mb[0].len() {
            if get_connection(mb, y, x) {
                ret = true;
            }
        }
    }
    ret
}

/*
fn get_expanded_border_points(
    mb: &Grid,
    points: &BTreeSet<(usize, usize)>,
) -> ((usize, usize), (usize, usize)) {
    let mut y_min = mb.len();
    let mut y_max = 0;
    let mut x_min = mb[0].len();
    let mut x_max = 0;

    for p in points {
        y_min = p.0.min(y_min);
        y_max = p.0.max(y_max);
        x_min = p.1.min(x_min);
        x_max = p.1.max(x_max);
    }

    if y_min > 0 {
        y_min -= 1;
    }
    if x_min > 0 {
        x_min -= 1;
    }
    if y_max < mb.len() - 1 {
        y_max += 1;
    }
    if x_max < mb[0].len() - 1 {
        x_max += 1;
    }

    ((y_min, y_max), (x_min, x_max))
}
*/

fn get_group(mb: &Grid, pos: &Point, visited: &mut Vec<Vec<bool>>) -> BTreeSet<(usize, usize)> {
    let mut group = BTreeSet::new();

    let mut queue = Vec::new();
    queue.push(*pos);
    while !queue.is_empty() {
        if let Some(p) = queue.pop() {
            if mb[p.y][p.x] == '.' {
                if !visited[p.y][p.x] {
                    visited[p.y][p.x] = true;

                    group.insert((p.y, p.x));
                    let mut nbs = mb.get_neighbours(&p, false);
                    queue.append(&mut nbs);
                }
            }
        }
    }

    group
}

/// Can the path still continue from pos through all `remaining` unvisited cells back to target?
/// Two cells are linked only if both of them can open towards each other.
fn is_connected(
    mb: &Grid,
    pos: &Point,
    from: &Point,
    target: &Point,
    visited: &Vec<Vec<bool>>,
    scratchvis: &mut Vec<Vec<bool>>,
    remaining: usize,
) -> bool {
    let mut reached = Vec::new();
    let mut found_target = false;

    let mut queue = Vec::new();
    queue.push(*pos);
    while let Some(p) = queue.pop() {
        let nbs: Vec<Point> = if mb[p.y][p.x] == '.' {
            mb.get_neighbours(&p, false)
                .into_iter()
                .filter(|n| mb[n.y][n.x] == '.' || get_next(mb, n).contains(&p))
                .collect()
        } else {
            get_next(mb, &p)
        };
        for n in nbs {
            if p == *pos && n == *from {
                continue;
            }
            if n == *target {
                found_target = true;
            } else if !visited[n.y][n.x] && !scratchvis[n.y][n.x] {
                scratchvis[n.y][n.x] = true;
                reached.push(n);
                queue.push(n);
            }
        }
    }

    for r in reached.iter() {
        scratchvis[r.y][r.x] = false;
    }

    found_target && reached.len() == remaining
}

fn sanity_check_dot(mb: &Grid, p: &Point) -> bool {
    let mut possible_connections = 4;
    if blocks_top(mb, p.y, p.x) {
        possible_connections -= 1;
    }

    if blocks_bot(mb, p.y, p.x) {
        possible_connections -= 1;
    }

    if blocks_left(mb, p.y, p.x) {
        possible_connections -= 1;
    }

    if blocks_right(mb, p.y, p.x) {
        possible_connections -= 1;
    }

    if possible_connections < 2 {
        return false;
    }

    let mut connections = 0;
    if connects_top(mb, p.y, p.x) {
        connections += 1;
    }

    if connects_bot(mb, p.y, p.x) {
        connections += 1;
    }

    if connects_left(mb, p.y, p.x) {
        connections += 1;
    }

    if connects_right(mb, p.y, p.x) {
        connections += 1;
    }

    if connections > 2 {
        return false;
    }


    true
}

fn sanity_check_point(mb: &Grid, p: &Point) -> bool {
    match mb[p.y][p.x] {
        '|' | '-' | 'F' | '7' | 'L' | 'J' => {
            let ns = get_next(mb, p);
            if ns.len() != 2 {
                return false;
            }
        }
        '.' => {return sanity_check_dot(mb, p);}
        _ => {
            return true;
        }
    }
    true
}

fn sanity_check_group(mb: &Grid, group: &BTreeSet<(usize, usize)>) -> bool {
    for p in group.iter() {
        let point = Point { y: p.0, x: p.1 };
        if !sanity_check_point(mb, &point) {
            return false;
        }

        let nbs = mb.get_neighbours(&point, false);
        for n in nbs {
            if !sanity_check_point(mb, &n) {
                return false;
            }
        }
    }

    true
}

fn fill_group(mb: &mut Grid, group: &BTreeSet<(usize, usize)>) -> bool {
    let mut result;
    loop {
        result = false;
        for p in group.iter() {
            if get_corner(mb, p.0, p.1) {
                result = true;
            }
        }
        for p in group.iter() {
            if get_connection(mb, p.0, p.1) {
                result = true;
            }
        }

        if !result {
            break;
        }
    }

    sanity_check_group(mb, group)
}

/*
fn get_groups(mb: &Grid) -> Vec<BTreeSet<(usize, usize)>> {
    let mut groups = Vec::new();

    let mut visited = vec![vec![false; mb[0].len()];mb.len()];

    for y in 0..mb.len() {
        for x in 0..mb[0].len() {
            if !visited[y][x] {
                if mb[y][x] == '.' {
                    groups.push(get_group(mb, &Point{x:x, y:y}, &mut visited));
                }
                visited[y][x] = true;
            }
        }
    }

    groups
}
    */

fn get_start(mb: &Grid) -> Option<Point> {
    if mb[0][0] == 'F' {
        return Some(Point { x: 0, y: 0 });
    }
    None
}

fn get_next(mb: &Grid, pos: &Point) -> Vec<Point> {
    let mut neighbours = Vec::new();
    let cpos = mb[pos.y][pos.x];
    match cpos {
        '|' => {
            if connects_top(mb, pos.y, pos.x) || is_dot(mb, pos, &Direction { y: -1, x: 0 }) {
                neighbours.push(Point {
                    x: pos.x,
                    y: pos.y - 1,
                })
            };
            if connects_bot(mb, pos.y, pos.x) || is_dot(mb, pos, &Direction { y: 1, x: 0 }) {
                neighbours.push(Point {
                    x: pos.x,
                    y: pos.y + 1,
                })
            };
        }
        '-' => {
            if connects_left(mb, pos.y, pos.x) || is_dot(mb, pos, &Direction { y: 0, x: -1 }) {
                neighbours.push(Point {
                    x: pos.x - 1,
                    y: pos.y,
                })
            };
            if connects_right(mb, pos.y, pos.x) || is_dot(mb, pos, &Direction { y: 0, x: 1 }) {
                neighbours.push(Point {
                    x: pos.x + 1,
                    y: pos.y,
                })
            };
        }
        'F' => {
            if connects_bot(mb, pos.y, pos.x) || is_dot(mb, pos, &Direction { y: 1, x: 0 }) {
                neighbours.push(Point {
                    x: pos.x,
                    y: pos.y + 1,
                })
            };
            if connects_right(mb, pos.y, pos.x) || is_dot(mb, pos, &Direction { y: 0, x: 1 }) {
                neighbours.push(Point {
                    x: pos.x + 1,
                    y: pos.y,
                })
            };
        }
        '7' => {
            if connects_bot(mb, pos.y, pos.x) || is_dot(mb, pos, &Direction { y: 1, x: 0 }) {
                neighbours.push(Point {
                    x: pos.x,
                    y: pos.y + 1,
                })
            };
            if connects_left(mb, pos.y, pos.x) || is_dot(mb, pos, &Direction { y: 0, x: -1 }) {
                neighbours.push(Point {
                    x: pos.x - 1,
                    y: pos.y,
                })
            };
        }
        'L' => {
            if connects_top(mb, pos.y, pos.x) || is_dot(mb, pos, &Direction { y: -1, x: 0 }) {
                neighbours.push(Point {
                    x: pos.x,
                    y: pos.y - 1,
                })
            };
            if connects_right(mb, pos.y, pos.x) || is_dot(mb, pos, &Direction { y: 0, x: 1 }) {
                neighbours.push(Point {
                    x: pos.x + 1,
                    y: pos.y,
                })
            };
        }
        'J' => {
            if connects_top(mb, pos.y, pos.x) || is_dot(mb, pos, &Direction { y: -1, x: 0 }) {
                neighbours.push(Point {
                    x: pos.x,
                    y: pos.y - 1,
                })
            };
            if connects_left(mb, pos.y, pos.x) || is_dot(mb, pos, &Direction { y: 0, x: -1 }) {
                neighbours.push(Point {
                    x: pos.x - 1,
                    y: pos.y,
                })
            };
        }
        _ => {}
    }

    neighbours
}

fn get_possible_dot(mb: &Grid, pos: &Point, from: &Point) -> Vec<char> {
    let mut cs = Vec::new();

    if mb[pos.y][pos.x] == '.' {
        let dir = Direction {
            x: pos.x as i32 - from.x as i32,
            y: pos.y as i32 - from.y as i32,
        };
        match dir {
            Direction { x: 0, y: 1 } => {
                //from top so we check left, bot, right
                if connects_bot(mb, pos.y, pos.x) || is_dot(mb, pos, &Direction { y: 1, x: 0 }) {
                    cs.push('|');
                }
                if connects_left(mb, pos.y, pos.x) || is_dot(mb, pos, &Direction { y: 0, x: -1 }) {
                    cs.push('J');
                }
                if connects_right(mb, pos.y, pos.x) || is_dot(mb, pos, &Direction { y: 0, x: 1 }) {
                    cs.push('L');
                }
            }
            Direction { x: 0, y: -1 } => {
                //from bot so we check left, top, right
                if connects_top(mb, pos.y, pos.x) || is_dot(mb, pos, &Direction { y: -1, x: 0 }) {
                    cs.push('|');
                }
                if connects_left(mb, pos.y, pos.x) || is_dot(mb, pos, &Direction { y: 0, x: -1 }) {
                    cs.push('7');
                }
                if connects_right(mb, pos.y, pos.x) || is_dot(mb, pos, &Direction { y: 0, x: 1 }) {
                    cs.push('F');
                }
            }
            Direction { x: 1, y: 0 } => {
                //from left so we check top, right, bot
                if connects_top(mb, pos.y, pos.x) || is_dot(mb, pos, &Direction { y: -1, x: 0 }) {
                    cs.push('J');
                }
                if connects_right(mb, pos.y, pos.x) || is_dot(mb, pos, &Direction { y: 0, x: 1 }) {
                    cs.push('-');
                }
                if connects_bot(mb, pos.y, pos.x) || is_dot(mb, pos, &Direction { y: 1, x: 0 }) {
                    cs.push('7');
                }
            }
            Direction { x: -1, y: 0 } => {
                //from right so we check top, left, bot
                if connects_top(mb, pos.y, pos.x) || is_dot(mb, pos, &Direction { y: -1, x: 0 }) {
                    cs.push('L');
                }
                if connects_left(mb, pos.y, pos.x) || is_dot(mb, pos, &Direction { y: 0, x: -1 }) {
                    cs.push('-');
                }
                if connects_bot(mb, pos.y, pos.x) || is_dot(mb, pos, &Direction { y: 1, x: 0 }) {
                    cs.push('F');
                }
            }
            _ => {}
        }
    }
    cs
}

fn explore(
    mb: &mut Grid,
    pos: &Point,
    from: &Point,
    target: &Point,
    visited: &mut Vec<Vec<bool>>,
    scratchvis: &mut Vec<Vec<bool>>,
    remaining: &mut usize,
) -> Option<Grid> {
    if pos != target {
        if !visited[pos.y][pos.x] {
            visited[pos.y][pos.x] = true;
            *remaining -= 1;
            if mb[pos.y][pos.x] != '.' {
                let nbs = get_next(mb, pos);
                for n in nbs {
                    if n != *from {
                        if let Some(g) = explore(mb, &n, pos, target, visited, scratchvis, remaining) {
                            return Some(g);
                        }
                    }
                }
            } else {
                let g = get_group(mb, pos, scratchvis);
                for ls in g.iter() {
                    scratchvis[ls.0][ls.1] = false;
                }
                let ps = get_possible_dot(mb, pos, from);
                for p in ps {
                    mb[pos.y][pos.x] = p;
                    if fill_group(mb, &g)
                        && is_connected(mb, pos, from, target, visited, scratchvis, *remaining)
                    {
                        let nbs = get_next(mb, pos);
                        for n in nbs {
                            if n != *from {
                                if let Some(g) =
                                    explore(mb, &n, pos, target, visited, scratchvis, remaining)
                                {
                                    return Some(g);
                                }
                            }
                        }
                    }
                    for ls in g.iter() {
                        mb[ls.0][ls.1] = '.'
                    }
                }
            }
            *remaining += 1;
            visited[pos.y][pos.x] = false;
        }
    } else {
        for y in 0..mb.len() {
            for x in 0..mb[0].len() {
                if !(mb[y][x] == '#' || visited[y][x] == true) {
                    return None;
                }
            }
        }
        return Some(mb.clone());
    }

    None
}

fn fill_known(mb: &mut Grid) {
    let mut result;
    loop {
        result = false;
        if get_corners(mb) {
            result = true;
        }
        if get_connections(mb) {
            result = true;
        }

        if !result {
            break;
        }
    }
}

fn find_path(mb: &Grid, start: &Point) -> Option<Grid> {
    let n = get_next(mb, start);

    let mut visited = vec![vec![false; mb[0].len()]; mb.len()];
    visited[start.y][start.x] = true;

    let mut mainb = mb.clone();

    let mut scratchvis = vec![vec![false; mb[0].len()]; mb.len()];

    // unvisited non-'#' cells, the start is already on the path
    let mut remaining = mb.iter().flatten().filter(|&&c| c != '#').count() - 1;

    explore(
        &mut mainb,
        &n[0],
        start,
        start,
        &mut visited,
        &mut scratchvis,
        &mut remaining,
    )
}

fn main() -> Result<(), Box<dyn Error>> {
    let file_path = get_first_arg()?;

    let mut mainboard: Grid = Grid::new();
    for line in fs::read_to_string(file_path)?.lines() {
        mainboard.push(line.chars().collect());
    }

    let start = Instant::now();

    fill_known(&mut mainboard);

    let time = get_print_time(&mainboard);

    let duration = start.elapsed();
    println!(
        "Part1: {} | {}s {}ms {}µs {}ns",
        time,
        duration.as_secs(),
        duration.subsec_millis(),
        duration.subsec_micros() % 1000,
        duration.subsec_nanos() % 1000
    );
    let start = Instant::now();

    if let Some(sp) = get_start(&mainboard) {
        // the recursion goes one level per cell of the loop (~19k): run it on a bigger stack
        let board = mainboard.clone();
        let path = std::thread::Builder::new()
            .stack_size(512 * 1024 * 1024)
            .spawn(move || find_path(&board, &sp))?
            .join()
            .expect("search thread panicked");
        if let Some(mb) = path {
            let time = get_print_time(&mb);
            let duration = start.elapsed();
            println!(
                "Part2: {} | {}s {}ms {}µs {}ns",
                time,
                duration.as_secs(),
                duration.subsec_millis(),
                duration.subsec_micros() % 1000,
                duration.subsec_nanos() % 1000
            );
        } else {
            println!("Part2: No solution found!");
        }
    } else {
        println!("No Start found!");
    }

    Ok(())
}
