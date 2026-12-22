//use std::collections::BTreeSet;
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

fn get_corners(mb: &mut Grid) {
    for y in 0..mb.len() {
        for x in 0..mb[0].len() {
            if mb[y][x] == '.' {
                let pos = Point { x: x, y: y };
                let nbs = mb.get_neighbours(&pos, false);
                if nbs.len() == 2 {
                    //corner point
                    if y == 0 && x == 0 {
                        mb[y][x] = 'F';
                    } else if y == mb.len() - 1 && x == 0 {
                        mb[y][x] = 'L';
                    } else if y == 0 && x == mb[0].len() - 1 {
                        mb[y][x] = '7';
                    } else {
                        mb[y][x] = 'J';
                    }
                } else if nbs.len() == 3 {
                    //boundary point
                    if y == 0 {
                        if blocks_left(mb, y, x)
                            || (connects_right(mb, y, x) && connects_bot(mb, y, x))
                        {
                            mb[y][x] = 'F'
                        }
                        if blocks_right(mb, y, x)
                            || (connects_left(mb, y, x) && connects_bot(mb, y, x))
                        {
                            mb[y][x] = '7'
                        }
                    } else if y == mb.len() - 1 {
                        if blocks_left(mb, y, x)
                            || (connects_right(mb, y, x) && connects_top(mb, y, x))
                        {
                            mb[y][x] = 'L'
                        }
                        if blocks_right(mb, y, x)
                            || (connects_left(mb, y, x) && connects_top(mb, y, x))
                        {
                            mb[y][x] = 'J'
                        }
                    } else if x == 0 {
                        if blocks_top(mb, y, x)
                            || (connects_right(mb, y, x) && connects_bot(mb, y, x))
                        {
                            mb[y][x] = 'F'
                        }
                        if blocks_bot(mb, y, x)
                            || (connects_right(mb, y, x) && connects_top(mb, y, x))
                        {
                            mb[y][x] = 'L'
                        }
                    } else {
                        if blocks_top(mb, y, x)
                            || (connects_left(mb, y, x) && connects_bot(mb, y, x))
                        {
                            mb[y][x] = '7'
                        }
                        if blocks_bot(mb, y, x)
                            || (connects_left(mb, y, x) && connects_top(mb, y, x))
                        {
                            mb[y][x] = 'J'
                        }
                    }
                } else {
                    if (connects_left(mb, y, x) && connects_top(mb, y, x))
                        || (blocks_bot(mb, y, x) && blocks_right(mb, y, x))
                    {
                        mb[y][x] = 'J'
                    } else if (connects_right(mb, y, x) && connects_top(mb, y, x))
                        || (blocks_bot(mb, y, x) && blocks_left(mb, y, x))
                    {
                        mb[y][x] = 'L'
                    } else if (connects_left(mb, y, x) && connects_bot(mb, y, x))
                        || (blocks_top(mb, y, x) && blocks_right(mb, y, x))
                    {
                        mb[y][x] = '7'
                    } else if (connects_right(mb, y, x) && connects_bot(mb, y, x))
                        || (blocks_top(mb, y, x) && blocks_left(mb, y, x))
                    {
                        mb[y][x] = 'F'
                    }
                }
            }
        }
    }
}

fn get_connection(mb: &mut Grid) {
    for y in 0..mb.len() {
        for x in 0..mb[0].len() {
            if mb[y][x] == '.' {
                if (connects_left(mb, y, x) && connects_right(mb, y, x))
                    || (blocks_top(mb, y, x) && blocks_bot(mb, y, x))
                {
                    mb[y][x] = '-';
                }
                if connects_top(mb, y, x) && connects_bot(mb, y, x)
                    || (blocks_left(mb, y, x) && blocks_right(mb, y, x))
                {
                    mb[y][x] = '|';
                }
            }
        }
    }
}

/*/
fn get_group(mb: &Grid, pos: &Point, visited: &mut Vec<Vec<bool>>) -> BTreeSet<(usize, usize)> {
    let mut group = BTreeSet::new();

    let mut queue = Vec::new();
    queue.push(*pos);
    while !queue.is_empty() {
        if let Some(p) = queue.pop() {
            if !visited[p.y][p.x] {
                visited[p.y][p.x] = true;
                if mb[p.y][p.x] == '.' {
                    group.insert((p.y, p.x));
                    let mut nbs = mb.get_neighbours(&p, false);
                    queue.append(&mut nbs);
                }
            }
        }
    }

    group
}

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
) -> Option<Grid> {
    if pos != target {
        if !visited[pos.y][pos.x] {
            visited[pos.y][pos.x] = true;
            if mb[pos.y][pos.x] != '.' {
                let nbs = get_next(mb, pos);
                for n in nbs {
                    if n != *from {
                        if let Some(g) = explore(mb, &n, pos, target, visited) {
                            return Some(g);
                        } 
                    }
                }
            } else {
                let ps = get_possible_dot(mb, pos, from);
                for p in ps {
                    mb[pos.y][pos.x] = p;
                    let nbs = get_next(mb, pos);
                    for n in nbs {
                        if n != *from {
                            if let Some(g) = explore(mb, &n, pos, target, visited) {
                                return Some(g);
                            } 
                        }
                    }
                }
                mb[pos.y][pos.x] = '.';
            }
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

fn find_path(mb: &Grid, start: &Point) -> Option<Grid> {
    let n = get_next(mb, start);

    let mut visited = vec![vec![false; mb[0].len()]; mb.len()];
    visited[start.y][start.x] = true;

    let mut mainb = mb.clone();

    if let Some(mainboard) = explore(&mut mainb, &n[0], start, start, &mut visited) {
        return Some(mainboard);
    }
    None
}

fn main() -> Result<(), Box<dyn Error>> {
    let file_path = get_first_arg()?;

    let mut mainboard: Grid = Grid::new();
    for line in fs::read_to_string(file_path)?.lines() {
        mainboard.push(line.chars().collect());
    }

    let start = Instant::now();

    loop {
        let mb = mainboard.clone();
        get_corners(&mut mainboard);
        get_connection(&mut mainboard);

        if mb == mainboard {
            break;
        }
    }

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

    /*
    let groups = get_groups(&mainboard);
    for g in groups {
        println!("{g:?}");
    }
    */

    if let Some(sp) = get_start(&mainboard) {
        if let Some(mb) = find_path(&mainboard, &sp) {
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
            println!("Part 2: No solution found!");
        }
    } else {
        println!("No Start found!");
    }

    Ok(())
}
