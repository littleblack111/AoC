#![feature(pattern)]

use std::{fmt::Display, time::Instant};

pub mod fetch;
pub mod read;

pub trait Aoc<T: Display> {
    fn part1(&mut self) -> T;

    fn part2(&mut self) -> T;

    fn solve_one(f: impl FnOnce() -> T) {
        let start = Instant::now();
        let result = f();
        println!(
            "{result} ({:?})",
            start.elapsed()
        );
    }

    fn solve(&mut self) {
        print!("Part 1\t");
        Self::solve_one(|| self.part1());
        print!("Part 2\t");
        Self::solve_one(|| self.part2());
    }
}
