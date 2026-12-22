use std::error::Error;
use std::ffi::OsString;
use std::time::Instant;
use std::{env, fs};

use regex::Regex;

fn get_first_arg() -> Result<OsString, Box<dyn Error>> {
    match env::args_os().nth(1) {
        None => Err(From::from("expected 1 argument, but got none")),
        Some(file_path) => Ok(file_path),
    }
}

fn iterate_string(seed: &mut String, n: usize) {
    if n < seed.len() {
        let mut sub = seed[n-1..2*n-1].to_string();
        sub = sub.chars().rev().collect();
        seed.push_str(&sub);
    }
}

fn get_password(seed: &String, pstart: usize, plength: usize) -> String {
    let mut pw = seed.clone();

    let mut count = 1;
    while pw.len() < (pstart + plength) as usize {
        iterate_string(&mut pw, count);
        count += 1;
    }

    pw[pstart-1..pstart+plength-1].to_string()
}

//string length is pw_len + n*(n+1) / 2 -> n^2 + n + 2*(pw_len - idx) = 0
fn get_index(pw_len: usize, idx: usize) -> usize {
    let a = 1 as f64;
    let b = 1 as f64;
    let c = 2f64 * (pw_len as f64 - idx as f64);
    let plus = (-b+f64::sqrt(f64::powf(b,2f64)-4f64*a*c)) / 2f64*a;
    let minus = (-b-f64::sqrt(f64::powf(b,2f64)-4f64*a*c)) / 2f64*a;
    let step;
    if plus > 0f64 {
        step = plus.ceil() as usize;
    }
    else {
        step = minus.ceil() as usize;
    }

    let prev_len = (step-1) * (step) / 2 + pw_len;
    let prev_idx = idx % prev_len;

    let nidx = step + (step - prev_idx);

    nidx
}

fn get_nth_character(seed: &String, c: usize) -> char {
    if c > 0 && c <= seed.len() {
        let ch: Vec<char> = seed.chars().collect();
        return ch[c - 1];
    }
    else {        
        let idx = get_index(seed.len(), c);
        return get_nth_character(seed, idx);
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let file_path = get_first_arg()?;

    let seedre = Regex::new(r"Seed: (\S+)\r?$").unwrap();
    let pstartre = Regex::new(r"Password start: (\d+)\r?$").unwrap();
    let plenre = Regex::new(r"Password length: (\d+)\r?$").unwrap();

    let mut seed = String::new();
    let mut pstart = 0;
    let mut plength = 0;

    for line in fs::read_to_string(file_path)?.lines() {
        for caps in seedre.captures_iter(line) {
            if let Some(str) = caps.get(1) {
                seed = str.as_str().to_string();
            }
        }

        for caps in pstartre.captures_iter(line) {
            if let Some(str) = caps.get(1) {
                pstart = str.as_str().parse::<usize>()?;
            }
        }

        for caps in plenre.captures_iter(line) {
            if let Some(str) = caps.get(1) {
                plength = str.as_str().parse::<usize>()?;
            }
        }
    }

    let start = Instant::now();

    let pw = get_password(&seed, pstart, plength);

    let duration = start.elapsed();

    println!(
        "Part1: {} | {}s {}ms {}µs {}ns",
        pw,
        duration.as_secs(),
        duration.subsec_millis(),
        duration.subsec_micros() % 1000,
        duration.subsec_nanos() % 1000
    );

    let start = Instant::now();

    let mut pw = Vec::new();
    let offset = 100000000000000usize;
    for i in pstart+offset..pstart+offset+plength {
        pw.push(get_nth_character(&seed, i));
    }

    let duration = start.elapsed();

    println!(
        "Part2: {} | {}s {}ms {}µs {}ns",
        pw.iter().collect::<String>(),
        duration.as_secs(),
        duration.subsec_millis(),
        duration.subsec_micros() % 1000,
        duration.subsec_nanos() % 1000
    );

    Ok(())
}
