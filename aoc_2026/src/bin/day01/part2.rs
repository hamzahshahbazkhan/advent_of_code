use crate::parse::{parse, Input};
use std::collections::HashMap;

pub fn solve(input: &str) -> u64 {
    let ids: Input = parse(input);
    let mut counts = HashMap::new();
    for id in ids {
        let count = counts.entry(id).or_insert(0);
        *count += 1;
    }
    let mut entries: Vec<_> = counts.into_iter().collect();
    entries.sort_by(|a, b| a.1.cmp(&b.1));

    let result: i64 = entries[0].0 * entries[1].0 * entries[2].0;
    result.try_into().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = r"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
    #[test]
    fn example() {
        assert_eq!(solve(EXAMPLE), 193050);
    }
}
