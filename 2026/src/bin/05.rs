#![feature(default_field_values)]

use aoc::{Aoc, fetch::fetch};
use itertools::Itertools;

#[derive(Debug)]
pub enum Instruction {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    AtoB(
        (
            usize,
            usize,
        ),
    ),
    Oct,
    Bksp,
}

impl From<String> for Instruction {
    fn from(value: String) -> Self {
        if let Ok(n) = value.parse() {
            return Instruction::Append(n);
        } else if value.starts_with('*') {
            // todo use strip start or wtv
            return Instruction::Multiply(value[1..].parse().unwrap());
        } else if value.starts_with('/') {
            return Instruction::Divide(value[1..].parse().unwrap());
        } else if value.contains("->") {
            let value: Vec<_> = value.split("->").collect();
            return Instruction::AtoB(
                (
                    value[0].parse().unwrap(),
                    value[1].parse().unwrap(),
                ),
            );
        } else if value == "oct" {
            return Instruction::Oct;
        } else if value == "bksp" {
            return Instruction::Bksp;
        }
        unreachable!()
    }
}

impl Instruction {
    pub fn exec(&self, n: usize) -> usize {
        match self {
            Instruction::Append(u) =>
                if n == 0 {
                    *u
                } else {
                    (n.to_string() + &u.to_string()).parse().unwrap()
                },
            Instruction::Multiply(u) => n * *u,
            Instruction::Divide(u) => n / *u,
            Instruction::AtoB((a, b)) => n
                .to_string()
                .replace(
                    &a.to_string(),
                    &b.to_string(),
                )
                .parse()
                .unwrap(),
            Instruction::Oct => format!(
                "{:o}",
                n
            )
            .parse()
            .unwrap(),
            Instruction::Bksp => {
                let mut n = n.to_string();
                n.pop();
                n.parse().unwrap_or(0)
            }
        }
    }
}

#[derive(Default)]
struct AOC {
	inst: Vec<Instruction>,
	n: usize = 0
}

impl AOC {
    fn new(inst: Vec<String>) -> Self {
        let mut v = Vec::new();
        for mut i in inst {
            i.pop();
            i.remove(0);
            v.push(i.into());
        }
        Self {
            inst: v,
            ..
        }
    }
}

impl Aoc<usize> for AOC {
    fn part1(&mut self) -> usize {
        let mut nums = Vec::new();

        for i1 in &self.inst {
            let n = i1.exec(0);
            if !nums.contains(&n) {
                nums.push(n);
            }
        }

        for (i1, i2) in self.inst.iter().cartesian_product(&self.inst) {
            let n = i2.exec(i1.exec(0));
            if !nums.contains(&n) {
                nums.push(n);
            }
        }

        for ((i1, i2), i3) in
            self.inst.iter().cartesian_product(&self.inst).cartesian_product(&self.inst)
        {
            let n = i3.exec(i2.exec(i1.exec(0)));
            if !nums.contains(&n) {
                nums.push(n);
            }
        }

        nums.iter().sum()
    }

    fn part2(&mut self) -> usize {
        let mut nums = vec![0];
        let mut cur = vec![0];

        while !cur.is_empty() {
            let mut next = Vec::new();
            for &val in &cur {
                for inst in &self.inst {
                    let mut n = inst.exec(val);
                    if n >= 10000 {
                        n = val;
                    }
                    if !nums.contains(&n) {
                        next.push(n);
                        nums.push(n);
                    }
                }
            }
            cur = next;
        }

        nums.iter().sum()
    }
}

fn main() {
    let mut input = fetch(
        5, " ",
    )
    .unwrap();
    input.last_mut().unwrap().pop();
    // let input =
    //     "[9] [*9] [/2] [1->9] [oct] [bksp]".split(" ").map(|s|
    // s.to_string()).collect::<Vec<_>>();

    AOC::new(input).solve();
}
