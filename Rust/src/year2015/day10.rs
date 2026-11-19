static INPUT: &str = include_str!("../../../input/2015/10.txt");

pub fn part_1() -> String {
    let mut result = INPUT.to_string();
    for _ in 0..40 {
        result = repetition(&result);
    }
    result.len().to_string()
}

pub fn part_2() -> String {
    let mut result = INPUT.to_string();
    for _ in 0..50 {
        result = repetition(&result);
    }
    result.len().to_string()
}

fn repetition(s: &str) -> String {
    let mut buf = String::new();
    let mut count = 1;
    let mut current = s.chars().next().unwrap();
    for c in s[1..].chars() {
        if c == current {
            count += 1;
        } else {
            buf.push_str(&format!("{}", count));
            buf.push(current);
            current = c;
            count = 1;
        }
    }
    buf.push_str(&format!("{}", count));
    buf.push(current);
    buf
}