static INPUT: &str = include_str!("../../../input/2015/11.txt");

pub fn part_1() -> String {
    let mut password = INPUT.lines().next().unwrap().to_owned();
    loop {
        password = count_up(&password);
        if validate_1(&password) {
            break;
        }
    }
    password
}

pub fn part_2() -> String {
    let mut password = part_1();
    loop {
        password = count_up(&password);
        if validate_1(&password) {
            break;
        }
    }
    password
}

fn count_up(s: &str) -> String {
    let mut password = s.chars().collect::<Vec<_>>();
    for i in 1..=8 {
        let current = password[8 - i];
        password[8 - i] = (current as u8 + 1) as char;
        if current < 'z' {
            break;
        } else {
            password[8 - i] = 'a';
        }
    }
    password.iter().collect::<String>()
}

fn validate_1(s: &str) -> bool {
    contains_straight_3(s)
        && !s.chars().any(|c| "iol".contains(c))
        && find_unique_pairs(s).len() >= 2
}

fn contains_straight_3(s: &str) -> bool {
    let chars = s.chars().collect::<Vec<char>>();
    for i in 0..chars.len()-2 {
        if chars[i] as u8 == (chars[i+1] as u8-1) && chars[i] as u8 == (chars[i+2] as u8-2) {
            return true;
        }
    }
    false
}

fn find_unique_pairs(s: &str) -> Vec<char> {
    let mut found = vec![];
    let mut current = '\0';
    for c in s.chars() {
        if c == current {
            found.push(current);
        } else {
            current = c;
        }
    }
    found.sort();
    found.dedup();
    found
}