#![feature(default_field_values)]
use std::fmt::Display;

/// started at 6:41pm
/// pause at 7:48
/// resume at 9:09
/// started part 2 at 9:25
use aoc::{Aoc, fetch::fetch};
use strum::{EnumIter, FromRepr, IntoEnumIterator};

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

impl Colors {
    fn distance_to(&self, next: &Colors) -> usize {
        let mut v: Vec<_> = Colors::iter().collect();
        let cn = (v.iter().position(|c| *self == *c).unwrap()) as isize;
        let mut nn = (v.iter().position(|c| *c == *next).unwrap()) as isize;
        let c = if nn < cn { nn + cn + (6 - cn) } else { nn };
        let a = if c - cn > 0 { (c - cn).try_into().unwrap() } else { 6 };
        // println!(
        //     "self: {self:#?} next: {next:#?} n: {a} cn: {cn} nn:
        // {nn}",
        // );
        a
    }
}

pub struct AOC {
	cur: usize = 0,
	map: Vec<Colors>
}

impl AOC {
    fn next(&mut self) {}

    fn new(map: Vec<String>) -> Self {
        let mut v = Vec::new();
        v.push(Colors::Red);
        for i in map {
            let c: Vec<_> = i.chars().collect();
            if c.len() > 0 {
                v.push(Colors::from(c[0]));
            }
        }

        Self {
            map: v,
            ..
        }
    }
}

fn main() {
    let mut input = fetch(
        2, "",
    )
    .unwrap()
    .clone();
    input.pop(); // elim last '\n'
    // let input = "rybryb".to_string().split("").map(|c|
    // c.to_string()).collect::<Vec<_>>();
    let mut aoc = AOC::new(input);
    aoc.solve();
}

impl Aoc<usize, usize> for AOC {
    fn part1(&mut self) -> usize {
        let mut cnt = 0;
        for (i, c) in self.map.iter().enumerate() {
            if i == self.map.len() - 1 {
                break;
            }
            cnt += c.distance_to(&self.map[i + 1]);
        }
        cnt
    }

    fn part2(&mut self) -> usize {
        let ptr = self.map.as_mut_ptr();
        for (i, c) in self.map.iter().enumerate() {
            let af = &self.map[i + 1..];
            for ii in (0..=6).rev() {
                // println!(
                //     "{}",
                //     Colors::from_repr(if ii == 6 { 0 } else { ii }).unwrap()
                // );
                let ii = Colors::from_repr(if ii == 6 { 0 } else { ii }).unwrap();
                let p = af.iter().position(|i| *i == ii);
                match p {
                    Some(o) => unsafe {
                        // print!(
                        //     "{}==",
                        //     af[o]
                        // );
                        // println!(
                        //     "{}",
                        //     self.map[i + o + 1]
                        // );
                        std::ptr::swap(
                            ptr.add(i),
                            ptr.add(i + o + 1),
                        );
                        break;
                    },
                    None => continue,
                };
                // break 'o;
            }
        }
        // self.map.remove(0);
        // println!(
        //     "{}",
        //     self.map.iter().map(|c| c.to_string()).collect::<String>()
        // );
        Self::part1(self)
    }
}
