use rand;
use std::io::stdin;

pub enum Commands {
    Roll(Roll),
    Repeat,
}

/// > repeat
/// or
/// > XdX (+X) (ADV|DIS) (DCX)
#[derive(Default, Clone, Copy)]
pub struct Roll {
    num: usize,
    dice: usize,
    modifier: isize,
    dc: Option<usize>,
    adv: Option<bool>,
}

struct RollResult {
    die_rolls: Vec<usize>,
    modifier: isize,
    dc: Option<usize>,
    adv: Option<bool>,
}

impl Roll {
    fn roll(&self) -> RollResult {
        let mut res = Vec::with_capacity(self.num);

        for i in res.iter_mut() {
            *i = rand::random_range(1..=self.dice);
        }

        RollResult {
            die_rolls: res,
            modifier: self.modifier,
            dc: self.dc,
            adv: self.adv,
        }
    }
}

impl RollResult {
    fn calculate(&self) -> isize {
        self.die_rolls.iter().sum::<usize>() as isize + self.modifier
    }

    fn check(&self) -> isize {
        match self.adv {
            Some(true) => {
                *self.die_rolls.iter().max().unwrap() as isize + self.modifier
            },
            Some(false) => {
                *self.die_rolls.iter().min().unwrap() as isize + self.modifier
            },
            None => {
                self.die_rolls[0] as isize + self.modifier
            },
        }
    }
}

fn main() {
    let mut input = String::with_capacity(80);
    let mut prev: Option<Roll> = None;

    loop {
        match repl_loop(&mut input, &mut prev) {
            Some(roll) => {
                let result = roll.roll();
                // TODO: RollResult display
                // How many successes/failures given a DC
                println!("{}", result);
                if roll.dice == 20 {
                    println!("{}", result.check());
                } else {
                    println!("{}", result.calculate());
                }
            }
            None => {
                println!("Improperly formatted command. Try again")
            }
        }
    }
}

fn repl_loop(input: &mut String, prev: &mut Option<Roll>) -> Option<Roll> {
    stdin()
        .read_line(input)
        .expect("If this don't work I can't fix it");
    if input.len() == 0 || input.contains("rep") {
        return *prev;
    }

    let mut input = input.split_whitespace();

    let (num, dice) =
        input
            .next()?
            .split_once('d')
            .and_then(|val| match (val.0.parse(), val.1.parse()) {
                (Ok(num), Ok(die)) => Some((num, die)),
                _ => None,
            })?;
    let modifier = input.next().and_then(|val| val.parse().ok()).unwrap_or(0);
    let adv = input.next().and_then(|val| match val {
        "ADV" | "adv" => Some(true),
        "DIS" | "dis" => Some(false),
        _ => None,
    });
    let dc = input.next().and_then(|val| val[2..].parse::<usize>().ok());

    let roll = Roll {
        num,
        dice,
        modifier,
        dc,
        adv,
    };

    *prev = Some(roll);

    Some(roll)
}
