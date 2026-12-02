use std::collections::HashMap;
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u64)]
enum Waypoint {
    R = 0,
    O = 1,
    Y = 2,
    G = 3,
    B = 4,
    V = 5,
}

impl TryFrom<char> for Waypoint {
    type Error = &'static str;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Waypoint::R),
            'o' => Ok(Waypoint::O),
            'y' => Ok(Waypoint::Y),
            'g' => Ok(Waypoint::G),
            'b' => Ok(Waypoint::B),
            'v' => Ok(Waypoint::V),
            _ => Err("Invalid OpCode"),
        }
    }
}

impl Waypoint {
    const MAX_VALUE: u64 = Self::V as u64;
}

fn get_dist(c: char, n: char) -> u64 {
    let c1 = Waypoint::try_from(c).unwrap() as u64;
    let c2 = Waypoint::try_from(n).unwrap() as u64;

    if c1 < c2 {
        return c2 - c1;
    }
    else if c1 == c2 {
        return Waypoint::MAX_VALUE + 1;
    }
    else {
        return (Waypoint::MAX_VALUE - c1 + 1) + c2;
    }
}

fn get_dist_covered(prog: &Vec<char>, dist_map: &mut HashMap<(char, char), u64>) -> u64 {
    let mut dist = 0;


    let mut cur = 'r';
    for pos in prog.iter() {
        let d = *dist_map
            .entry((cur, *pos))
            .or_insert_with(|| get_dist(cur, *pos));

        dist = dist + d;
        cur = *pos;
    }

    return dist;
}

fn get_furthest(prog: &Vec<char>, dist_map: &mut HashMap<(char, char), u64>) -> u64 {
    let mut dist = 0;

    let mut to_visit: Vec<char> = ['r', 'o', 'y', 'g', 'b', 'v'].to_vec();
    to_visit.retain(|waypoint| prog.contains(waypoint));
    let mut cur = 'r';

    let mut max_pos = 0;
    let mut max_dist = 0;
    let mut next = 'r';    

    while !to_visit.is_empty() {
        println!("{to_visit:?}");
        for (p, n) in to_visit.iter().enumerate() {
            let d = *dist_map
            .entry((cur, *n))
            .or_insert_with(|| get_dist(cur, *n));
            if d > max_dist  {
                max_pos = p;
                max_dist = d;
                next = *n;
            }
        }

        let counts = prog.iter().filter(|c| **c == next).count() as u64;        
        println!("{cur}, {next} -> {max_dist} | {counts}");
        dist = dist + max_dist + (Waypoint::MAX_VALUE + 1) * (counts - 1);
        cur = next;
        max_dist = 0;
        to_visit.remove(max_pos);
    }

    return dist;
}

fn main() -> Result<(), Box<dyn Error>> {
    let file_path = get_first_arg()?;

    let mut prog: Vec<char> = Vec::new();
    for line in fs::read_to_string(file_path)?.lines() {
        for c in line.chars() {
            prog.push(c)
        }
    }

    let mut dist_map: HashMap<(char, char), u64> = HashMap::new();

    let start = Instant::now();

    let dist = get_dist_covered(&prog, &mut dist_map);

    let duration = start.elapsed();
    println!(
        "Part1: {} | {}s {}ms {}µs {}ns",
        dist,
        duration.as_secs(),
        duration.subsec_millis(),
        duration.subsec_micros() % 1000,
        duration.subsec_nanos() % 1000
    );

    let start = Instant::now();

    let dist = get_furthest(&prog, &mut dist_map);
    let duration = start.elapsed();
    println!(
        "Part2: {} | {}s {}ms {}µs {}ns",
        dist,
        duration.as_secs(),
        duration.subsec_millis(),
        duration.subsec_micros() % 1000,
        duration.subsec_nanos() % 1000
    );

    Ok(())
}
