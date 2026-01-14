use rand;
use std::{hint::unreachable_unchecked, io::{Write, stdin, stdout}};

pub enum Commands {
    Roll(Roll),
    Repeat,
}

/// > repeat
/// or
/// > XdX (+X)
/// or
/// > check (ADV|DIS) (DCX) (+|-)X
#[derive(Default, Debug, Clone, Copy)]
pub enum Roll {
    #[default]
    Repeat,
    // Yes the usize/isize here but u32 in Check is purposeful I want each to fit into
    // one register
    Dmg {
        num: usize,
        dice: usize,
        modifier: isize,
    },
    Check {
        adv: Option<bool>,
        dc: Option<u32>,
        modifier: Option<i32>,
        num: Option<u32>,
    },
}

impl Roll {
    // Roll cannot be Roll::Repeat
    // 
    // I'm not maiking the function unsafe because I'm the only one
    // using it and I'm only doing it once.
    fn output_roll(&self) {
        match self {
            &Roll::Dmg { num, dice, modifier } => {
                let mut sum = 0;
                for i in 1..=num {
                    let val = rand::random_range(1..=dice);
                    println!("Roll {i}: {val}");
                    sum += val;
                }

                let total = sum as isize + modifier;
                if modifier == 0 {
                    println!("Total: {total}");
                } else {
                    println!("Total {sum}{modifier:+}: {total}");
                }
            },
            &Roll::Check { adv, dc, modifier, num } => todo!(),
            Roll::Repeat => unsafe { unreachable_unchecked() },
        }
    }
}

fn main() {
    let mut input = String::with_capacity(80);
    let mut prev: Option<Roll> = None;

    loop {
        print!("> ");
        stdout().flush().unwrap();
        match repl_loop(&mut input, &mut prev) {
            Some(roll) => {
                if matches!(roll, Roll::Repeat) {
                    if prev.is_some() {
                        prev.unwrap().output_roll();
                    } else {
                        println!("Cannot repeat previous roll");
                    }
                    continue;
                }

                roll.output_roll();
            }
            None => {
                println!("Improperly formatted command. Try again")
            }
        }
        input.clear();
        println!();
    }
}

fn repl_loop(input: &mut String, prev: &mut Option<Roll>) -> Option<Roll> {
    stdin()
        .read_line(input)
        .expect("If this don't work I can't fix it");
    if input.len() == 0 || input.contains("rep") {
        return Some(Roll::Repeat);
    }

    let mut in_iter = input.split_whitespace();
    if input.contains("check") {
        // advance past the check
        let _ = in_iter.next();
        let mut adv = None;
        let mut dc = None;
        let mut modifier = None;
        let mut num = None;

        for arg in in_iter {
            if arg.contains("DC") | arg.contains("dc") {
                dc = Some(arg[2..].parse().ok()?);
            }

            if arg.contains("ADV") | arg.contains("adv") {
                adv = Some(true);
            }

            if arg.contains("DIS") | arg.contains("dis") {
                adv = Some(false);
            }

            if arg.contains("-") | arg.contains("+") {
                modifier = Some(arg.parse().ok()?);
            }

            num = arg.parse().ok();
        }

        let roll = Roll::Check {
            adv,
            dc,
            modifier,
            num,
        };

        *prev = Some(roll);

        Some(roll)
    } else {
        let (num, dice) = in_iter
            .next().unwrap()
            .split_once('d')
            .and_then(|val| {
                match (val.0.parse(), val.1.parse()) {
                    (Ok(num), Ok(die)) => Some((num, die)),
                    _ => None,
                }
            })?;
        let modifier = in_iter
            .next()
            .and_then(|val| val.parse().ok())
            .unwrap_or(0);

        let roll = Roll::Dmg {
            num,
            dice,
            modifier,
        };

        *prev = Some(roll);

        Some(roll)
    }
}
