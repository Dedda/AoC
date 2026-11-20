use itertools::Itertools;

static INPUT: &str = include_str!("../../../input/2020/06.txt");

pub fn part_1() -> String {
    p1(INPUT).to_string()
}

fn p1(input: &str) -> usize {
    let groups = input.split("\n\n");
    groups.map(|group|
        group.chars()
            .filter(|c| c .is_alphabetic())
            .sorted()
            .dedup()
            .count())
    .sum()
}

pub fn part_2() -> String {
    p2(INPUT).to_string()
}

fn p2(input: &str) -> usize {
    let groups = input.split("\n\n");
    groups.map(|group| {
        let lines = group.lines().collect::<Vec<_>>();
        let answers = group.chars()
            .filter(|c| c.is_alphabetic())
            .sorted()
            .dedup();
        answers
            .filter(|&a| lines.iter().all(|line| line.contains(a)))
            .count()
    })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::{p1, p2};

    const INPUT: &str = r#"abc

a
b
c

ab
ac

a
a
a
a

b"#;

    #[test]
    fn part_1() {
        assert_eq!(11, p1(INPUT));
    }

    #[test]
    fn part_2() {
        assert_eq!(6, p2(INPUT));
    }
}