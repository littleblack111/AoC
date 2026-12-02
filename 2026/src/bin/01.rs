use std::{collections::HashMap, fmt::Display};

use aoc::{Aoc, fetch::fetch, input};

pub struct AOC {
    hm: HashMap<String, usize>,
}

impl AOC {
    fn new(input: Vec<String>) -> Self {
        let mut hm = HashMap::new();
        for i in input {
            if let Some(v) = hm.get_mut(&i) {
                *v += 1;
            } else {
                hm.insert(
                    i, 1,
                );
            }
        }

        Self {
            hm,
        }
    }
}

impl Aoc<usize> for AOC {
    fn part1(&mut self) -> usize {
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

    fn part2(&mut self) -> usize {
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
    let mut aoc = AOC::new(input);
    aoc.solve();
}
