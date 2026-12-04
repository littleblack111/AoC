use std::fmt::Display;

use aoc::{Aoc, fetch::fetch};
use strum::{EnumIter, FromRepr};

#[derive(Debug, EnumIter, FromRepr, PartialEq, Eq)]
pub enum Colors {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl From<char> for Colors {
    fn from(s: char) -> Self {
        match s {
            'r' => Colors::Red,
            'o' => Colors::Orange,
            'y' => Colors::Yellow,
            'g' => Colors::Green,
            'b' => Colors::Blue,
            'v' => Colors::Violet,
            _ => panic!("invalid color: {s}",),
        }
    }
}

impl Display for Colors {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Colors::Red => "r",
                Colors::Orange => "o",
                Colors::Yellow => "y",
                Colors::Green => "g",
                Colors::Blue => "b",
                Colors::Violet => "v",
            }
        )
    }
}

pub struct AOC {
    inst: Vec<Vec<Colors>>,
}

impl AOC {
    fn countMin(inst: &[Colors]) -> usize {
        let mut min = inst.len();
        for i in 0..inst.len() {
            for ii in i..inst.len() {
                let ins = &inst[i..ii];
                let range = ii - i;
                if range == 0 {
                    continue;
                }
                let mut matches = true;
                let mut fini = 0;
                for iii in (0..inst.len()).step_by(range) {
                    if inst[iii..iii + range] != *ins {
                        matches = false
                    }
                    fini = iii;
                }
                if !matches {
                    continue;
                }
                matches = true;
                for (iii, c) in inst.iter().skip(fini).enumerate() {
                    if ins[iii] != *c {
                        matches = false;
                        break;
                    }
                }
                if matches {
                    min = min.min(ii);
                }
            }
        }
        min
    }

    pub fn new(inst: Vec<String>) -> Self {
        let mut int = Vec::new();
        for i in inst {
            let mut iint = Vec::new();
            for c in i.chars() {
                iint.push(Colors::from(c));
            }
            int.push(iint);
        }
        Self { inst: int }
    }
}

impl Aoc<usize> for AOC {
    fn part1(&mut self) -> usize {
        todo!()
    }

    fn part2(&mut self) -> usize {
        todo!()
    }
}

fn main() {
    AOC::countMin(&[Colors::Red, Colors::Violet, Colors::Red, Colors::Violet]);
    let input = fetch(4, "\n").unwrap();
    AOC::new(input);
}
