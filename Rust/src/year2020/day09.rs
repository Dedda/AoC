use itertools::Itertools;

static INPUT: &str = include_str!("../../../input/2020/09.txt");

pub fn part_1() -> String {
    p1(INPUT, 25).to_string()
}

fn p1(input: &str, preamble: usize) -> usize {
    let numbers = input.lines().map(|line| line.parse().unwrap()).collect::<Vec<_>>();
    let offset_pairs = (1..=preamble).cartesian_product(1..=preamble).filter(|(x, y)| x != y).collect::<Vec<_>>();
    (preamble..numbers.len()).find(|index| {
        offset_pairs.iter().all(|(ox, oy)| {
            numbers[*index] != numbers[index - ox] + numbers[index - oy]
        })
    }).map(|index| numbers[index]).unwrap()
}

pub fn part_2() -> String {
    p2(INPUT, 25).to_string()
}

fn p2(input: &str, preamble: usize) -> usize {
    let num = p1(input, preamble);
    let numbers: Vec<usize> = input.lines().map(|line| line.parse().unwrap()).collect::<Vec<_>>();
    for index in 0..numbers.len() {
        let mut n = 1;
        while index + n <= numbers.len() {
            let range = &numbers[index..=(index + n)];
            let sum: usize = range.iter().sum();
            if sum == num {
                return range.iter().min().unwrap() + range.iter().max().unwrap();
            }
            if sum > num {
                break;
            }
            n += 1;
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::{p1, p2};

    const INPUT: &str = r#"35
20
15
25
47
40
62
55
65
95
102
117
150
182
127
219
299
277
309
576"#;

    #[test]
    fn part_1() {
        assert_eq!(127, p1(INPUT, 5));
    }

    #[test]
    fn part_2() {
        assert_eq!(62, p2(INPUT, 5));
    }
}