use std::{collections::HashMap, fmt::Display};

use aoc::{Aoc, fetch::fetch, input};

pub struct AOC {
    hm: HashMap<String, usize>,
}

impl AOC {
    fn new() -> Self {
        Self {
            hm: HashMap::new(),
        }
    }
}

impl Aoc<String, usize> for AOC {
    fn part1(&mut self, input: Vec<String>) -> impl std::fmt::Display {
        for i in input {
            println!("{i}");
            if let Some(v) = self.hm.get_mut(&i) {
                *v += 1;
            } else {
                self.hm.insert(
                    i, 1,
                );
            }
        }
        let mut top1 = "";
        let mut top1_value = 0;
        let mut top2 = "";
        let mut top2_value = 0;
        let mut top3 = "";
        let mut top3_value = 0;
        self.hm.iter().for_each(
            |(k, v)| {
                if *v > top1_value {
                    top3 = top2;
                    top3_value = top2_value;
                    top2 = top1;
                    top2_value = top1_value;
                    top1 = k;
                    top1_value = *v;
                } else if *v > top2_value {
                    top3 = top2;
                    top3_value = top2_value;
                    top2 = k;
                    top2_value = *v;
                } else if *v > top3_value {
                    top3 = k;
                    top3_value = *v;
                }
            },
        );

        top1.parse::<usize>().unwrap()
            * top2.parse::<usize>().unwrap()
            * top3.parse::<usize>().unwrap()
    }

    fn part2(&mut self, input: Vec<String>) -> usize {
        let mut v: Vec<_> = self.hm.iter().collect();
        v.sort_by(|a, b| a.1.cmp(b.1));
        v[0].0.parse::<usize>().unwrap()
            * v[1].0.parse::<usize>().unwrap()
            * v[2].0.parse::<usize>().unwrap()
    }
}

fn main() {
    let input = fetch(
        1, '\n',
    )
    .unwrap();
    let mut aoc = AOC::new();
    println!(
        "{}",
        aoc.part1(input.clone())
    );
    println!(
        "{}",
        aoc.part2(input)
    );
}
