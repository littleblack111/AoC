#![feature(pattern)]

use std::{fmt::Display, time::Instant};

pub mod fetch;
pub mod read;

pub trait Aoc<T, U: Display> {
    fn part1(&mut self, input: Vec<T>) -> impl Display;

    fn part2(&mut self, input: Vec<T>) -> impl Display;

    fn solve(f: impl FnOnce() -> U) {
        let start = Instant::now();
        let result = f();
        println!(
            "{result} ({:?})",
            start.elapsed()
        );
    }
}
