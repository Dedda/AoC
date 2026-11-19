static INPUT: &str = include_str!("../../../input/2015/05.txt");

pub fn part_1() -> String {
    let bad = ["ab", "cd", "pq", "xy"];
    INPUT
        .lines()
        .filter(|line| !bad.iter().any(|bad| line.contains(bad)))
        .filter(|line| {
            line.chars()
                .filter(|c| ['a', 'e', 'i', 'o', 'u'].contains(c))
                .count()
                >= 3
        })
        .filter(|line| {
            let mut chars = line.chars().collect::<Vec<char>>();
            chars.dedup();
            chars.len() < line.len()
        })
        .count().to_string()
}

pub fn part_2() -> String {
    INPUT
        .lines()
        .filter(|line| {
            (0..line.len() - 2)
                .into_iter()
                .any(|i| line[i + 2..].contains(&line[i..i + 2]))
        })
        .filter(|line| {
            (0..line.len() - 2).into_iter().any(|i| {
                let chars = line[i..(i + 3)].chars().collect::<Vec<char>>();
                chars[0] == chars[2]
            })
        })
        .count().to_string()
}