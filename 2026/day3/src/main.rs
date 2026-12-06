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

fn get_squares(forest: &Grid) -> u64 {
    let mut squares = 0;

    for y1 in 0..forest.len() {
        for x1 in 0..forest[0].len() {
            if forest[y1][x1] == '#' {
                for x2 in x1 + 1..forest[0].len() {
                    if forest[y1][x2] == '#' {
                        let dist = x2 - x1;
                        let y2 = y1 + dist;
                        if y2 < forest.len() {
                            if forest[y2][x1] == '#' && forest[y2][x2] == '#' {
                                squares = squares + 1;
                            }
                        }
                    }
                }
            }
        }
    }

    squares
}

fn get_squares_with_rot(forest: &Grid) -> u64 {
    let mut squares = 0;

    for y1 in 0..forest.len() {
        for x1 in 0..forest[0].len() {
            if forest[y1][x1] == '#' {
                for x2 in x1 + 1..forest[0].len() {
                    for y2 in y1..forest.len() {
                        if forest[y2][x2] == '#' {
                            let distx = x2 - x1;
                            let disty = y2 - y1;

                            let (Some(x3), Some(x4)) =
                                (x2.checked_sub(disty), x1.checked_sub(disty))
                            else {
                                continue;
                            };
                            let y3 = y2 + distx;
                            let y4 = y1 + distx;

                            // x3 <= x2 and x4 <= x1, so both are already < width
                            if y3 < forest.len() && y4 < forest.len() {
                                if forest[y3][x3] == '#' && forest[y4][x4] == '#' {
                                    squares = squares + 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    squares
}

fn main() -> Result<(), Box<dyn Error>> {
    let file_path = get_first_arg()?;

    let mut forest: Grid = Grid::new();
    for line in fs::read_to_string(file_path)?.lines() {
        forest.push(line.chars().collect());
    }

    let start = Instant::now();

    let squares = get_squares(&forest);

    let duration = start.elapsed();
    println!(
        "Part1: {} | {}s {}ms {}µs {}ns",
        squares,
        duration.as_secs(),
        duration.subsec_millis(),
        duration.subsec_micros() % 1000,
        duration.subsec_nanos() % 1000
    );
    let start = Instant::now();

    let squares = get_squares_with_rot(&forest);

    let duration = start.elapsed();
    println!(
        "Part2: {} | {}s {}ms {}µs {}ns",
        squares,
        duration.as_secs(),
        duration.subsec_millis(),
        duration.subsec_micros() % 1000,
        duration.subsec_nanos() % 1000
    );

    Ok(())
}
