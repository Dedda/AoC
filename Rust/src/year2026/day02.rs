use itertools::Itertools;
use std::collections::HashMap;
use std::ops::Index;
use std::str::FromStr;

static INPUT: &str = include_str!("../../../input/2026/02.txt");
static PATTERN: &str = "roygbv";

pub fn part_1() -> String {
    p1(INPUT).to_string()
}

fn p1(input: &str) -> usize {
    walk(input.trim().chars())
}

pub fn part_2() -> String {
    p2(INPUT).to_string()
}

fn p2(input: &str) -> usize {
    let rotated_pattern = "oygbvr";
    let input = input.trim().chars().sorted_by(|a, b| {
        rotated_pattern.find(*b).unwrap().cmp(&rotated_pattern.find(*a).unwrap())
    });
    walk(input)
}

fn walk(input: impl Iterator<Item = char>) -> usize {
    let pattern = PATTERN.chars().collect::<Vec<_>>();
    input.fold(0, |mut pos, c| {
        pos += 1;
        while c != pattern[pos % pattern.len()] {
            pos += 1;
        }
        pos
    })
}

#[cfg(test)]
mod tests {
    use super::{p1, p2};

    #[test]
    fn part_1() {
        assert_eq!(16, p1("obbvb"));
    }

    #[test]
    fn part_2() {
        assert_eq!(32, p2("rybryb"));
    }
}