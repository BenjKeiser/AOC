use regex::Regex;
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

#[derive(Clone, PartialEq, Eq, Hash, Debug, Ord, PartialOrd)]
struct Conditional {
    comp: char,
    val: i64,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug, Ord, PartialOrd)]
struct Instruction {
    op: char,
    val: i64,
    cond: Option<Conditional>,
}

fn run_program(program: &Vec<Instruction>, initial: i64) -> i64 {
    let mut acc = initial;
    for inst in program.iter() {
        let applies = match &inst.cond {
            Some(c) => match c.comp {
                '<' => acc < c.val,
                '>' => acc > c.val,
                _ => unreachable!("unknown comparison {}", c.comp),
            },
            None => true,
        };

        if applies {
            acc = match inst.op {
                '+' => acc + inst.val,
                '-' => inst.val - acc,
                _ => unreachable!("unknown op {}", inst.op),
            };
        }
    }

    acc
}

fn main() -> Result<(), Box<dyn Error>> {
    let file_path = get_first_arg()?;

    let addre = Regex::new(r"acc \+ ([+-]?\d+)(?: if acc ([<>]=?) ([+-]?\d+))?\r?$").unwrap();
    let subre = Regex::new(r"([+-]?\d+) \- acc(?: if acc ([<>]=?) ([+-]?\d+))?\r?$").unwrap();

    let mut program = Vec::new();

    for line in fs::read_to_string(file_path)?.lines() {
        if let Some(s) = line.split(" = ").nth(1) {
            for c in addre.captures_iter(s) {
                if let Some(str) = c.get(1) {
                    let value = str.as_str().parse::<i64>()?;
                    match (c.get(2), c.get(3)) {
                        (Some(op), Some(v)) => {
                            let comp = op.as_str();
                            let cval = v.as_str().parse::<i64>()?;
                            program.push(Instruction {
                                op: '+',
                                val: value,
                                cond: Some(Conditional {
                                    comp: comp.chars().nth(0).unwrap(),
                                    val: cval,
                                }),
                            });
                        }
                        _ => program.push(Instruction {
                            op: '+',
                            val: value,
                            cond: None,
                        }),
                    }
                }
            }

            for c in subre.captures_iter(s) {
                if let Some(str) = c.get(1) {
                    let value = str.as_str().parse::<i64>()?;
                    match (c.get(2), c.get(3)) {
                        (Some(op), Some(v)) => {
                            let comp = op.as_str();
                            let cval = v.as_str().parse::<i64>()?;
                            program.push(Instruction {
                                op: '-',
                                val: value,
                                cond: Some(Conditional {
                                    comp: comp.chars().nth(0).unwrap(),
                                    val: cval,
                                }),
                            });
                        }
                        _ => program.push(Instruction {
                            op: '-',
                            val: value,
                            cond: None,
                        }),
                    }
                }
            }
        }
    }

    let start = Instant::now();

    let location = run_program(&program, 2026);

    let duration = start.elapsed();

    println!(
        "Part1: {} | {}s {}ms {}µs {}ns",
        location,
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
