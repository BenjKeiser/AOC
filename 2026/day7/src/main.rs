use regex::Regex;
use z3::ast::Real;
use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::ffi::OsString;
use std::time::Instant;
use std::{env, fs};
use z3::{self, SatResult, Solver};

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
                        (p0.0 + p1.0) / 2,
                        (p0.1 + p1.1) / 2,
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

fn get_variables(
    resolved: &HashMap<String, (i32, i32)>,
    between: &HashMap<String, Vec<(String, String)>>,
    positions: &HashMap<String, Vec<(i32, i32, String)>>,
) -> HashSet<String> {
    let mut variables = HashSet::new();

    for (k, _v) in resolved {
        variables.insert(k.to_string());
    }
    for (k, vs) in between {
        variables.insert(k.to_string());
        for v in vs {
            variables.insert(v.0.to_string());
            variables.insert(v.1.to_string());
        }
    }
    for (k, vs) in positions {
        variables.insert(k.to_string());
        for v in vs {
            variables.insert(v.2.to_string());
        }
    }
    variables
}


fn solve_unique(solver: &Solver, var: &Real) -> Option<f64> {
    let v = solver.check_and_get_model(var, true)?;

    // Check that no other value is possible
    solver.push();
    solver.assert(var.ne(&v));
    let unique = solver.check() == SatResult::Unsat;
    solver.pop(1).unwrap();

    if !unique {
        eprintln!("warning: {v} is not the only solution");
    }
    Some(v.approx_f64())
}

fn solve_z3(
    resolved: &HashMap<String, (i32, i32)>,
    between: &HashMap<String, Vec<(String, String)>>,
    positions: &HashMap<String, Vec<(i32, i32, String)>>,
    target: &str,
) -> (f64, f64) {
    let variables = get_variables(resolved, between, positions);

    let mut vars = HashMap::new();
    for v in variables {
        let f = Real::new_const(v.as_str());
        vars.insert(v, f);
    }

    let solver_x = Solver::new();
    let solver_y = Solver::new();

    for (k, v) in resolved.iter() {
        solver_x.assert(vars[k].eq(Real::from_rational(v.0 as i64, 1)));
        solver_y.assert(vars[k].eq(Real::from_rational(v.1 as i64, 1)));
    }

    for (k, vs) in between.iter() {
        for v in vs {
            solver_x.assert(vars[k].eq((&vars[&v.0] + &vars[&v.1]) / Real::from_rational(2, 1)));
            solver_y.assert(vars[k].eq((&vars[&v.0] + &vars[&v.1]) / Real::from_rational(2, 1)));
        }
    }

    for (k, vs) in positions.iter() {
        for v in vs {
            solver_x.assert((&vars[k] - &vars[&v.2]).eq(Real::from_rational(v.0 as i64, 1)));
            solver_y.assert((&vars[k] - &vars[&v.2]).eq(Real::from_rational(v.1 as i64, 1)));
        }
    }

    let x = solve_unique(&solver_x, &vars[target]).expect("x unsat");
    let y = solve_unique(&solver_y, &vars[target]).expect("y unsat");

    (x, y)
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

    let mut r = resolved.clone();
    let pos = find_position(&mut r, &between, &positions, &"SHOVEL".to_string()).unwrap();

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

    let pos = solve_z3(&resolved, &between, &positions, "X");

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
