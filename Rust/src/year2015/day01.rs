static INPUT: &str = include_str!("../../../input/2015/01.txt");

pub fn part_1() -> String {
    format!("{}", INPUT.chars().map(to_direction).sum::<isize>())
}

pub fn part_2() -> String {
    (INPUT.chars().map(to_direction)
        .enumerate()
        .fold((0, 0), |acc, (i, x)| if acc.1 >= 0 { (i, acc.1 + x) } else { acc }).0 + 1)
        .to_string()
}

fn to_direction(c: char) -> isize {
    match c {
        '(' => 1,
        ')' => -1,
        _ => 0
    }
}