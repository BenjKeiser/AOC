use std::collections::HashMap;
use std::error::Error;
use std::ffi::OsString;
use std::time::Instant;
use std::{env, fs};

const INSTRUCTIONS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn get_first_arg() -> Result<OsString, Box<dyn Error>> {
    match env::args_os().nth(1) {
        None => Err(From::from("expected 1 argument, but got none")),
        Some(file_path) => Ok(file_path),
    }
}

fn get_min_instructions(barcode: &Vec<char>) -> u32 {
    let instr = 0;

    //get the legible characters
    let legible: Vec<(usize, &char)> = barcode
        .iter()
        .enumerate()
        .filter(|(_p, c)| INSTRUCTIONS.contains(c))
        .collect();

    //no chars legible, we can just use any character
    if legible.len() == 0 {
        return 1;
    } else {
        let mut leg_map: HashMap<char, Vec<usize>> = HashMap::new();
        for (p, c) in &legible {
            leg_map.entry(**c).or_default().push(*p);
        }
        if leg_map.len() == 1 {
            return 1;
        } else {
            let max_len = barcode.len();

            for n in 1..max_len + 1 {
                let mut valid = true;
                for z in 0..n {
                    let mut char = barcode[z];
                    for k in 0..max_len / n + 1{
                        let idx: usize = z + k * n;
                        if idx < max_len {
                            let c = barcode[idx];
                            if c != '?' {
                                if char != '?' {
                                    if c != char {
                                        valid = false;
                                    }
                                } else {
                                    char = c;
                                }
                            }
                        }
                    }
                }
                if valid {
                    return n as u32;
                }
            }
        }
    }

    instr
}

fn main() -> Result<(), Box<dyn Error>> {
    let file_path = get_first_arg()?;

    let mut barcodes: Vec<Vec<char>> = Vec::new();
    for line in fs::read_to_string(file_path)?.lines() {
        barcodes.push(line.chars().collect());
    }

    let start = Instant::now();

    let instructions = barcodes
        .iter()
        .map(|b| get_min_instructions(b))
        .sum::<u32>();

    let duration = start.elapsed();
    println!(
        "Part1: {} | {}s {}ms {}µs {}ns",
        instructions,
        duration.as_secs(),
        duration.subsec_millis(),
        duration.subsec_micros() % 1000,
        duration.subsec_nanos() % 1000
    );

    let start = Instant::now();

    let all: Vec<char> = barcodes.concat();
    let instructions = get_min_instructions(&all);

    let duration = start.elapsed();
    println!(
        "Part2: {} | {}s {}ms {}µs {}ns",
        instructions,
        duration.as_secs(),
        duration.subsec_millis(),
        duration.subsec_micros() % 1000,
        duration.subsec_nanos() % 1000
    );

    Ok(())
}
