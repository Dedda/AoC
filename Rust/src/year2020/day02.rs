static INPUT: &str = include_str!("../../../input/2020/02.txt");

pub fn part_1() -> String {
    p1(INPUT).to_string()
}

fn p1(input: &str) -> usize {
    parse_input(input)
        .filter(|(Policy(a, b, c), password)| {
            let count = password.chars().filter(|&x| *c == x).count();
            *a <= count && *b >= count
        })
        .count()
}

pub fn part_2() -> String {
    p2(INPUT).to_string()
}

fn p2(input: &str) -> usize {
    parse_input(input)
        .filter(|(Policy(a, b, c), password)| {
            let chars = password.chars().collect::<Vec<char>>();
            (chars[*a] == *c) ^ (chars[*b] == *c)
        })
        .count()
}

fn parse_input(input: &str) -> impl Iterator<Item=(Policy, &str)> {
    input.lines()
        .map(|line| line.split_once(':').unwrap())
        .map(|(policy, password)| {
            let (range, letter) = policy.split_once(' ').unwrap();
            let (a, b) = range.split_once('-').unwrap();
            (Policy(a.parse().unwrap(), b.parse().unwrap(), letter.chars().next().unwrap()), password)
        })
}

struct Policy(usize, usize, char);

#[cfg(test)]
mod tests {
    use super::{p1, p2};

    const INPUT: &str = r#"1-3 a: abcde
1-3 b: cdefg
2-9 c: ccccccccc"#;

    #[test]
    fn part_1() {
        assert_eq!(2, p1(INPUT));
    }

    #[test]
    fn part_2() {
        assert_eq!(1, p2(INPUT));
    }
}