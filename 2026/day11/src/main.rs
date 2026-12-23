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

fn reverse_program(program: &[Instruction], target: i64) -> Vec<(i64, i64)> {
    // set of acc values as sorted, disjoint, inclusive ranges
    let mut ranges: Vec<(i64, i64)> = vec![(target, target)];

    for inst in program.iter().rev() {
        let mut next = Vec::with_capacity(ranges.len() * 2);
        // inverse of the applied op on a range
        let inv = |(lo, hi): (i64, i64)| match inst.op {
            '+' => (lo - inst.val, hi - inst.val),
            '-' => (inst.val - hi, inst.val - lo),
            _ => unreachable!(),
        };
        // range where the condition is true
        let (tlo, thi) = match &inst.cond {
            None => (i64::MIN, i64::MAX),
            Some(c) => match c.comp {
                '<' => (i64::MIN, c.val - 1),
                '>' => (c.val + 1, i64::MAX),
                _ => unreachable!(),
            },
        };
        for &r in &ranges {
            // op applied: preimage must satisfy the condition
            let (a, b) = inv(r);
            let (a, b) = (a.max(tlo), b.min(thi));
            if a <= b { next.push((a, b)); }
            // op skipped: value unchanged, condition must be false
            if inst.cond.is_some() {
                let (lo, hi) = r;
                if tlo == i64::MIN {
                    let a = lo.max(thi + 1);
                    if a <= hi { next.push((a, hi)); }
                } else {
                    let b = hi.min(tlo - 1);
                    if lo <= b { next.push((lo, b)); }
                }
            }
        }
        // merge overlapping / adjacent ranges
        next.sort_unstable();
        ranges.clear();
        for (lo, hi) in next {
            match ranges.last_mut() {
                Some(last) if lo <= last.1.saturating_add(1) => last.1 = last.1.max(hi),
                _ => ranges.push((lo, hi)),
            }
        }
    }
    ranges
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

    let ranges = reverse_program(&program, 2026);
    let location: i64 = ranges.iter().map(|(a, b)| b - a + 1).sum();

    let duration = start.elapsed();

    println!(
        "Part2: {} | {}s {}ms {}µs {}ns",
        location,
        duration.as_secs(),
        duration.subsec_millis(),
        duration.subsec_micros() % 1000,
        duration.subsec_nanos() % 1000
    );

    Ok(())
}
