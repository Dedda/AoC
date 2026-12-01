use itertools::Itertools;
use std::collections::HashMap;
use std::str::FromStr;

static INPUT: &str = include_str!("../../../input/2026/01.txt");

pub fn part_1() -> String {
    p1(INPUT).to_string()
}

fn p1(input: &str) -> usize {
    let numbers = parse_and_count(input);
    let sorted = numbers.iter().sorted_by(|a, b| b.1.cmp(a.1)).map(|(n, _)| *n).collect::<Vec<_>>();
    sorted[0..3].iter().product()
}

pub fn part_2() -> String {
    p2(INPUT).to_string()
}

fn p2(input: &str) -> usize {
    let numbers = parse_and_count(input);
    let sorted = numbers.iter().sorted_by(|a, b| a.1.cmp(b.1)).map(|(n, _)| *n).collect::<Vec<_>>();
    sorted[0..3].iter().product()
}

fn parse_and_count(input: &str) -> HashMap<usize, usize> {
    input.lines().map(usize::from_str).filter_map(Result::ok).fold(HashMap::new(), |mut acc, n| {
        *acc.entry(n).or_insert(0) += 1;
        acc
    })
}

#[cfg(test)]
mod tests {
    use super::{p1, p2};

    const INPUT: &str = r#"57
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
76"#;

    #[test]
    fn part_1() {
        assert_eq!(186276, p1(INPUT));
    }

    #[test]
    fn part_2() {
        assert_eq!(193050, p2(INPUT));
    }
}