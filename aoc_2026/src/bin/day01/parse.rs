pub type Input = Vec<i64>;

pub fn parse(input: &str) -> Input {
    input.lines().map(|l| l.trim().parse().unwrap()).collect()
}
