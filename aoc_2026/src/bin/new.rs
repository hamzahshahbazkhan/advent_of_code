use std::{env, fs, path::Path};

const MAIN: &str = r##"mod parse;
mod part1;
mod part2;
use std::{fs, time::Instant};

fn main() {
    let input = fs::read_to_string("inputs/{D}.txt").expect("missing input file");
    let input = input.trim_end();
    let t = Instant::now();
    println!("Part 1: {}  ({:?})", part1::solve(input), t.elapsed());
    let t = Instant::now();
    println!("Part 2: {}  ({:?})", part2::solve(input), t.elapsed());
}
"##;

const PARSE: &str = r##"pub type Input = Vec<i64>;

pub fn parse(input: &str) -> Input {
    input.lines().map(|l| l.trim().parse().unwrap()).collect()
}
"##;

const PART: &str = r##"use crate::parse::{parse, Input};

pub fn solve(input: &str) -> u64 {
    let _data: Input = parse(input);
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = r"1
2
3";
    #[test]
    fn example() {
        assert_eq!(solve(EXAMPLE), 0);
    }
}
"##;

fn main() {
    let n: u32 = env::args()
        .nth(1)
        .expect("usage: cargo run --bin new -- 5")
        .parse()
        .expect("day must be a number");
    let name = format!("day{:02}", n);
    let dir = Path::new("src/bin").join(&name);
    if dir.exists() {
        eprintln!("{name} exists");
        return;
    }
    fs::create_dir_all(&dir).unwrap();
    fs::create_dir_all("inputs").unwrap();
    fs::write(dir.join("main.rs"), MAIN.replace("{D}", &name)).unwrap();
    fs::write(dir.join("parse.rs"), PARSE).unwrap();
    fs::write(dir.join("part1.rs"), PART).unwrap();
    fs::write(dir.join("part2.rs"), PART).unwrap();
    let inp = format!("inputs/{name}.txt");
    if !Path::new(&inp).exists() {
        fs::write(&inp, "").unwrap();
    }
    println!("created {name}; paste input into {inp}");
}
