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

fn main() -> Result<(), Box<dyn Error>> {
    let file_path = get_first_arg()?;

    let mut ids: Vec<u32> = Vec::new();
    for line in fs::read_to_string(file_path)?.lines() {
        ids.push(line.parse::<u32>()?);
    }

    let start = Instant::now();

    let mut counts = HashMap::new();

    for id in ids {
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut sorted: Vec<_> = counts.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1)); // highest count first

    let mut mult = 1;
    for (id, _cnt) in sorted.iter().take(3) {
        mult = mult * id;
    }

    let duration = start.elapsed();
    println!(
        "Part1: {} | {}s {}ms {}µs {}ns",
        mult,
        duration.as_secs(),
        duration.subsec_millis(),
        duration.subsec_micros() % 1000,
        duration.subsec_nanos() % 1000
    );
    let start = Instant::now();

    let mut mult = 1;
    for (id, _cnt) in sorted.iter().rev().take(3) {
        mult = mult * id;
    }

    let duration = start.elapsed();
    println!(
        "Part2: {} | {}s {}ms {}µs {}ns",
        mult,
        duration.as_secs(),
        duration.subsec_millis(),
        duration.subsec_micros() % 1000,
        duration.subsec_nanos() % 1000
    );

    Ok(())
}
