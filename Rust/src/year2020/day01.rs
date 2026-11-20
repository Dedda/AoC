use std::str::FromStr;
use itertools::Itertools;

static INPUT: &str = include_str!("../../../input/2020/01.txt");

pub fn part_1() -> String {
    p1(INPUT).to_string()
}

fn p1(input: &str) -> usize {
    let numbers = input.lines().map(usize::from_str).filter_map(Result::ok).collect::<Vec<_>>();
    let (x, y) = numbers.iter()
        .cartesian_product(&numbers)
        .find(|&(a, b)| a + b == 2020)
        .unwrap();
    x * y
}

pub fn part_2() -> String {
    p2(INPUT).to_string()
}

fn p2(input: &str) -> usize {
    let numbers = input.lines().map(usize::from_str).filter_map(Result::ok).collect::<Vec<_>>();
    let ((x, y), z) = numbers.iter()
        .cartesian_product(&numbers)
        .cartesian_product(&numbers)
        .find(|&((a, b), c)| a + b + c == 2020)
        .unwrap();
    x * y * z
}

#[cfg(test)]
mod tests {
    use super::{p1, p2};

    const INPUT: &str = r#"1721
979
366
299
675
1456"#;

    #[test]
    fn part_1() {
        assert_eq!(514579, p1(INPUT));
    }

    #[test]
    fn part_2() {
        assert_eq!(241861950, p2(INPUT));
    }
}