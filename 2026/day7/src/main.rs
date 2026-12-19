use regex::Regex;
use std::collections::HashMap;
use std::error::Error;
use std::ffi::OsString;
use std::time::Instant;
use std::{cmp, env, fs};

fn get_first_arg() -> Result<OsString, Box<dyn Error>> {
    match env::args_os().nth(1) {
        None => Err(From::from("expected 1 argument, but got none")),
        Some(file_path) => Ok(file_path),
    }
}

fn find_position(
    resolved: &mut HashMap<String, (i32, i32)>,
    between: &HashMap<String, Vec<(String, String)>>,
    positions: &HashMap<String, Vec<(i32, i32, String)>>,
    target: &String,
) -> Option<(i32, i32)> {
    if let Some(p) = resolved.get(target) {
        return Some(*p);
    } else if let Some(p_vec) = between.get(target) {
        for p in p_vec {
            if let Some(p0) = find_position(resolved, between, positions, &p.0) {
                if let Some(p1) = find_position(resolved, between, positions, &p.1) {
                    let pos = (
                        (p0.0 - p1.0).abs() / 2 + cmp::min(p0.0, p1.0),
                        (p0.1 - p1.1).abs() / 2 + cmp::min(p0.1, p1.1),
                    );
                    resolved.insert(target.to_string(), pos);
                    return Some(pos);
                }
            }
        }
    } else if let Some(p_vec) = positions.get(target) {
        for p in p_vec {
            if let Some(loc) = find_position(resolved, between, positions, &p.2) {
                let pos = (p.0 + loc.0, p.1 + loc.1);
                resolved.insert(target.to_string(), pos);
                return Some(pos);
            }
        }
    } else {
        println!("Should never get here.... {}", target);
    }

    None
}

fn main() -> Result<(), Box<dyn Error>> {
    let file_path = get_first_arg()?;

    let fixre = Regex::new(r"(?m)^(\S+) is at (\d+),(\d+)\r?$").unwrap();
    let betre = Regex::new(r"(?m)^(\S+) is between (\S+) and (\S+)\r?$").unwrap();
    let locre = Regex::new(r"(?m)^(\S+) is ([+-]?\d+),([+-]?\d+) from (\S+)\r?$").unwrap();

    let mut resolved = HashMap::new();

    let mut between: HashMap<String, Vec<(String, String)>> = HashMap::new();

    let mut positions: HashMap<String, Vec<(i32, i32, String)>> = HashMap::new();

    for line in fs::read_to_string(file_path)?.lines() {
        for caps in fixre.captures_iter(line) {
            if let Some(str) = caps.get(1) {
                let loc = str.as_str().to_string();
                if let Some(str) = caps.get(2) {
                    let x = str.as_str().parse::<i32>()?;
                    if let Some(str) = caps.get(3) {
                        let y = str.as_str().parse::<i32>()?;
                        resolved.insert(loc, (x, y));
                    }
                }
            }
        }

        for caps in betre.captures_iter(line) {
            if let Some(str) = caps.get(1) {
                let loc = str.as_str().to_string();
                if let Some(str) = caps.get(2) {
                    let loca = str.as_str().to_string();
                    if let Some(str) = caps.get(3) {
                        let locb = str.as_str().to_string();
                        between.entry(loc).or_default().push((loca, locb));
                    }
                }
            }
        }

        for caps in locre.captures_iter(line) {
            if let Some(str) = caps.get(1) {
                let loc = str.as_str().to_string();
                if let Some(str) = caps.get(2) {
                    let x = str.as_str().parse::<i32>()?;
                    if let Some(str) = caps.get(3) {
                        let y = str.as_str().parse::<i32>()?;
                        if let Some(str) = caps.get(4) {
                            let z = str.as_str().to_string();
                            positions.entry(loc).or_default().push((x, y, z));
                        }
                    }
                }
            }
        }
    }

    let start = Instant::now();

    let pos = find_position(&mut resolved, &between, &positions, &"SHOVEL".to_string()).unwrap();

    let duration = start.elapsed();

    println!(
        "Part1: {:?} | {}s {}ms {}µs {}ns",
        pos,
        duration.as_secs(),
        duration.subsec_millis(),
        duration.subsec_micros() % 1000,
        duration.subsec_nanos() % 1000
    );

    let start = Instant::now();

    let pos = find_position(&mut resolved, &between, &positions, &"X".to_string());

    let duration = start.elapsed();

    println!(
        "Part2: {:?} | {}s {}ms {}µs {}ns",
        pos,
        duration.as_secs(),
        duration.subsec_millis(),
        duration.subsec_micros() % 1000,
        duration.subsec_nanos() % 1000
    );

    Ok(())
}
