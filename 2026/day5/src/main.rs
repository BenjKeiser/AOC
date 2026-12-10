use std::collections::HashSet;
use std::error::Error;
use std::ffi::OsString;
use std::time::Instant;
use std::{env, fs};

#[derive(Debug, Clone, Copy, PartialEq, Hash, Eq)]
#[repr(u8)]
enum Operation {
    Append = 0,
    Mult = 1,
    Div = 2,
    Repl = 3,
    Oct = 4,
    Bksp = 5,
}

impl Operation {
    fn to_op(s: &str) -> Operation {
        match s {
            "*" => return Operation::Mult,
            "/" => return Operation::Div,
            "->" => return Operation::Repl,
            "oct" => return Operation::Oct,
            "bksp" => return Operation::Bksp,
            _ => return Operation::Append,
        };
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Hash, Eq)]
struct Button {
    funct: Operation,
    val_a: u8,
    val_b: u8,
}

impl Button {
    fn to_button(s: &str) -> Option<Button> {
        if s.len() > 1 {
            let strings = split_up(s);

            let fun;
            let mut val_a = 0;
            let mut val_b = 0;

            if strings.len() < 3 {
                fun = Operation::to_op(strings[0]);
                if fun == Operation::Append {
                    val_a = strings[0].parse::<u8>().unwrap();
                } else {
                    if strings.len() != 1 {
                        val_a = strings[1].parse::<u8>().unwrap();
                    }
                }
            } else {
                val_a = strings[0].parse::<u8>().unwrap();
                fun = Operation::to_op(strings[1]);
                val_b = strings[2].parse::<u8>().unwrap();
            }

            return Some(Button {
                funct: fun,
                val_a: val_a,
                val_b: val_b,
            });
        }
        None
    }

    fn perform_op(self: Self, input: &Vec<u8>) -> Vec<u8> {
        let mut output: Vec<u8> = Vec::new();
        match self.funct {
            Operation::Append => {
                if !(input.len() == 1 && input[0] == 0) {
                    output = input.to_vec();
                }
                output.push(self.val_a)
            }
            Operation::Mult => {
                let n = vec_to_int(input) * self.val_a as u64;
                output = int_to_vec(n, 10)
            }
            Operation::Div => {
                let n = vec_to_int(input) / self.val_a as u64;
                output = int_to_vec(n, 10)
            }
            Operation::Repl => {
                for n in input.iter() {
                    if *n == self.val_a {
                        output.push(self.val_b)
                    } else {
                        output.push(*n)
                    }
                }
            }
            Operation::Oct => {
                let n = vec_to_int(input);
                output = int_to_vec(n, 8)
            }
            Operation::Bksp => output = input[0..input.len() - 1].to_vec(),
        }
        output
    }
}

fn split_up(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let bytes = s.as_bytes();
    for i in 1..=bytes.len() {
        if i == bytes.len() || bytes[i].is_ascii_digit() != bytes[i - 1].is_ascii_digit() {
            out.push(&s[start..i]);
            start = i;
        }

        if bytes[i] == b']' {
            if start != i {
                out.push(&s[start..i]);
            }
            break;
        }
    }
    out
}

fn vec_to_int(input: &Vec<u8>) -> u64 {
    input.iter().fold(0, |acc, &d| acc * 10 + d as u64)
}

fn int_to_vec(input: u64, base: u64) -> Vec<u8> {
    let mut back = Vec::new();
    let mut m = input;
    loop {
        back.push((m % base) as u8);
        m /= base;
        if m == 0 {
            break;
        }
    }
    back.reverse(); // [1, 2, 3]

    back
}

fn get_first_arg() -> Result<OsString, Box<dyn Error>> {
    match env::args_os().nth(1) {
        None => Err(From::from("expected 1 argument, but got none")),
        Some(file_path) => Ok(file_path),
    }
}

fn get_numbers(buttons: &Vec<Button>, current: Vec<u8>, numbers: &mut HashSet<u64>, combinations: &mut HashSet<(u64, Button)>, depth: u32, abort: bool) {
    numbers.insert(vec_to_int(&current));
    if depth >= 3 && abort {
        return;
    }

    for b in buttons {
        let n = vec_to_int(&current);
        if !combinations.contains(&(n, *b)) || abort {
            combinations.insert((n, *b));
            let c = b.perform_op(&current);
            if !c.is_empty() && c.len() <= 4 {
                get_numbers(buttons, c, numbers, combinations, depth + 1, abort);
            }
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let file_path = get_first_arg()?;

    let mut buttons = Vec::new();
    for b in fs::read_to_string(file_path)?.split("[") {
        if let Some(but) = Button::to_button(b) {
            buttons.push(but);
        }
    }

    let start = Instant::now();

    let s = [0].to_vec();
    let mut numbers = HashSet::new();
    let mut combinations = HashSet::new();

    get_numbers(&buttons, s, &mut numbers, &mut combinations,  0, true);

    let sum = numbers.iter().sum::<u64>();

    let duration = start.elapsed();
    println!(
        "Part1: {} | {}s {}ms {}µs {}ns",
        sum,
        duration.as_secs(),
        duration.subsec_millis(),
        duration.subsec_micros() % 1000,
        duration.subsec_nanos() % 1000
    );

    let start = Instant::now();

    let s = [0].to_vec();
    let mut numbers = HashSet::new();
    let mut combinations = HashSet::new();

    get_numbers(&buttons, s, &mut numbers, &mut combinations, 0, false);

    let sum = numbers.iter().sum::<u64>();


    let duration = start.elapsed();
    println!(
        "Part2: {} | {}s {}ms {}µs {}ns",
        sum,
        duration.as_secs(),
        duration.subsec_millis(),
        duration.subsec_micros() % 1000,
        duration.subsec_nanos() % 1000
    );

    Ok(())
}
