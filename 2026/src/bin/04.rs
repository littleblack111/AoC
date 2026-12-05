#![feature(
    nonpoison_mutex,
    sync_nonpoison
)]

use std::{
    fmt::Display,
    io::{Write, stdout},
    sync::{mpsc, nonpoison::Mutex},
    thread,
    time::Instant,
};

use aoc::{Aoc, fetch::fetch};
use crossterm::{
    cursor::{RestorePosition, SavePosition},
    execute,
};
use strum::{EnumIter, FromRepr, IntoEnumIterator};

use rayon::prelude::*;

#[derive(Debug, EnumIter, FromRepr, PartialEq, Eq, Clone, Copy)]
pub enum Colors {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    // can only be constructed from ?
    Unknown,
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
            '?' => Colors::Unknown,
            _ => panic!("invalid color: {s}",),
        }
    }
}

// impl Display for Colors {
//     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
//         write!(
//             f,
//             "{}",
//             match self {
//                 Colors::Red => "r",
//                 Colors::Orange => "o",
//                 Colors::Yellow => "y",
//                 Colors::Green => "g",
//                 Colors::Blue => "b",
//                 Colors::Violet => "v",
//             }
//         )
//     }
// }

pub struct AOC {
    inst: Vec<Vec<Colors>>,
}

impl AOC {
    fn count_min(inst: &[Colors]) -> usize {
        let mut min = inst.len();
        for i in 0..inst.len() {
            (i..inst.len()).for_each(
                |ii| {
                    let range = ii - i;
                    if range == 0 {
                        return;
                    }
                    let ins = &inst[i..ii];
                    let mut matches = true;
                    let mut fini = 0;
                    for iii in (0..inst.len()).step_by(range) {
                        if iii + range < inst.len() && inst[iii..iii + range] != *ins {
                            matches = false
                        }
                        fini = iii;
                    }
                    if !matches {
                        return;
                    }
                    matches = true;
                    for (iii, c) in inst.iter().skip(fini).enumerate() {
                        if ins[iii] != *c {
                            matches = false;
                            break;
                        }
                    }
                    if matches {
                        // if range == 1 {
                        //     println!("i: {i} ii:{ii} range: {range}");
                        // }
                        min = min.min(range);
                    }
                },
            );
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
        Self {
            inst: int,
        }
    }
}

impl Aoc<usize> for AOC {
    fn part1(&mut self) -> usize {
        // println!();
        let mins = Mutex::new(Vec::new());
        let (tx, rx) = mpsc::channel();
        let l = self.inst.len();
        thread::spawn(
            move || {
                let mut stdout = stdout();
                _ = execute!(
                    stdout,
                    SavePosition
                );
                let mut prog = 0;
                let start = Instant::now();

                for _ in rx {
                    // if i < prog {
                    //     continue;
                    // }
                    // prog = i;
                    prog += 1;
                    print!(
                        "{:.2}% ({} left) (eta: {}s)",
                        prog as f64 / l as f64 * 100.0,
                        l - prog,
                        if prog == 0 || prog >= l {
                            0
                        } else {
                            (start.elapsed().as_secs_f64() * (l - prog) as f64 / prog as f64) as u64
                        }
                    );
                    _ = stdout.flush();
                    _ = execute!(
                        stdout,
                        RestorePosition
                    );
                }
            },
        );
        self.inst.par_iter().for_each(
            |v| {
                let mut min = v.len();
                let mut unknowns = Vec::new();
                let mut has_unknown = false;
                for (ii, c) in v.iter().enumerate() {
                    if *c == Colors::Unknown {
                        unknowns.push(ii);
                        has_unknown = true;
                    }
                }
                if !has_unknown {
                    min = min.min(AOC::count_min(v));
                }
                let palette: Vec<Colors> =
                    Colors::iter().filter(|c| *c != Colors::Unknown).collect();

                let mut ppos = vec![0; unknowns.len()];
                let mut v = v.clone();

                loop {
                    for (ii, &idx) in unknowns.iter().enumerate() {
                        v[idx] = palette[ppos[ii]];
                    }

                    min = min.min(AOC::count_min(&v));

                    let mut pos = 0;
                    while pos < ppos.len() {
                        ppos[pos] += 1;
                        if ppos[pos] < palette.len() {
                            break;
                        }
                        ppos[pos] = 0;
                        pos += 1;
                    }

                    if pos == ppos.len() {
                        break;
                    }
                }
                _ = tx.send(());

                mins.lock().push(min);
            },
        );
        // print!("\r");
        // for (i, ii) in unknowns {
        //     let min = (
        //         self.inst[0].len() - 1,
        //         0,
        //     );
        //     mins.push(AOC::countMin(&self.inst[min.1]));
        // }
        mins.lock().iter().sum()
    }

    fn part2(&mut self) -> usize {
        self.inst = vec![self.inst.clone().into_iter().flatten().collect()];
        self.part1()
    }
}

fn main() {
    let input = fetch(
        4, "\n",
    )
    .unwrap();
    // let input = vec!["o??v???y".to_string()];
    AOC::new(input).solve()
}
