mod parse;
mod part1;
mod part2;
use std::{fs, time::Instant};

fn main() {
    let input = fs::read_to_string("inputs/day01.txt").expect("missing input file");
    let input = input.trim_end();
    let t = Instant::now();
    println!("Part 1: {}  ({:?})", part1::solve(input), t.elapsed());
    let t = Instant::now();
    println!("Part 2: {}  ({:?})", part2::solve(input), t.elapsed());
}
