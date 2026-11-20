use std::collections::BTreeSet;
use itertools::Itertools;

static INPUT: &str = include_str!("../../../input/2020/05.txt");

pub fn part_1() -> String {
    p1(INPUT).to_string()
}

fn p1(input: &str) -> usize {
    input.lines().map(|line| {
        let row = line[0..7].chars().fold(0, |acc, c| {
            let acc = acc << 1;
            if c == 'B' { acc + 1 } else { acc }
        });
        let seat = line[7..].chars().fold(0, |acc, c| {
            let acc = acc << 1;
            if c == 'R' { acc + 1 } else { acc }

        });
        row * 8 + seat
    }).max().unwrap()
}

pub fn part_2() -> String {
    p2(INPUT).to_string()
}

fn p2(input: &str) -> usize {
    let seats = input.lines().map(|line| {
        let row = line[0..7].chars().fold(0, |acc, c| {
            let acc = acc << 1;
            if c == 'B' { acc + 1 } else { acc }
        });
        let seat = line[7..].chars().fold(0, |acc, c| {
            let acc = acc << 1;
            if c == 'R' { acc + 1 } else { acc }

        });
        row * 8 + seat
    }).sorted().collect::<BTreeSet<usize>>();
    (1..0b1111111)
        .flat_map(|row| (0..8).map(move |seat| row * 8 + seat))
        .find(|seat| {
        !seats.contains(seat) && seats.contains(&(seat - 1)) && seats.contains(&(seat + 1))
    }).unwrap()
}

#[cfg(test)]
mod tests {
    use super::p1;

    const INPUT: &str = r#"BFFFBBFRRR
FFFBBBFRRR
BBFFBBFRLL"#;

    #[test]
    fn part_1() {
        assert_eq!(820, p1(INPUT));
    }
}