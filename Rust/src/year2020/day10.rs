static INPUT: &str = include_str!("../../../input/2020/10.txt");

pub fn part_1() -> String {
    p1(INPUT).to_string()
}

fn p1(input: &str) -> usize {
    let mut adapters = input.lines().map(|l| l.parse().unwrap()).collect::<Vec<usize>>();
    adapters.sort();
    let (_, ones, threes) = adapters.iter().fold((0, 0, 0), |(last, ones, threes), i| {
        let diff = i - last;
        match diff {
            1 => (*i, ones + 1, threes),
            3 => (*i, ones, threes + 1),
            _ => (*i, ones, threes),
        }
    });
    ones * (threes + 1)
}

pub fn part_2() -> String {
    p2(INPUT).to_string()
}

fn p2(input: &str) -> usize {
    let mut adapters = input.lines().map(|l| l.parse().unwrap()).collect::<Vec<usize>>();
    adapters.sort();
    count_ranges(&adapters)
}

fn count_ranges(adapters: &[usize]) -> usize {
    let mut joltages = vec![0; adapters.len()];
    joltages[0] = adapters[0];
    for i in 1..adapters.len() {
        joltages[i] = adapters[i] - adapters[i - 1];
    }
    joltages
        .split(|x| *x == 3)
        .filter(|group| group.len() > 1)
        .map(|group| match group.len() -1  {
            1 => 2,
            2 => 4,
            3 => 7,
            _ => 1,
        }).product()
}

#[cfg(test)]
mod tests {
    use super::{p1, p2};

    const INPUT_1: &str = r#"16
10
15
5
1
11
7
19
6
12
4"#;
    const INPUT_2: &str = r#"28
33
18
42
31
14
46
20
48
47
24
23
49
45
19
38
39
11
1
32
25
35
8
17
7
9
4
2
34
10
3"#;

    #[test]
    fn part_1() {
        assert_eq!(35, p1(INPUT_1));
        assert_eq!(220, p1(INPUT_2));
    }

    #[test]
    fn part_2() {

        assert_eq!(8, p2(INPUT_1));
        assert_eq!(19208, p2(INPUT_2));
    }
}