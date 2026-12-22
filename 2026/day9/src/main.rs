use std::error::Error;
use std::ffi::OsString;
use std::time::Instant;
use std::{env, fs};

use grid::Grid;

fn get_first_arg() -> Result<OsString, Box<dyn Error>> {
    match env::args_os().nth(1) {
        None => Err(From::from("expected 1 argument, but got none")),
        Some(file_path) => Ok(file_path),
    }
}

fn get_base_time(c: &char) -> usize{
    match c {
        '-' => 2,
        '|' => 3,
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
            time += get_base_time(&mb[y][x]) * (1+y+x*1000);
        }
    }
    time
}

fn main() -> Result<(), Box<dyn Error>> {
    let file_path = get_first_arg()?;

    let mut mainboard: Grid = Grid::new();
    for line in fs::read_to_string(file_path)?.lines() {
        mainboard.push(line.chars().collect());
    }

    let start = Instant::now();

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
