static INPUT: &str = include_str!("../../../input/2015/04.txt");

// TODO: parallelize

pub fn part_1() -> String {
    let mut count = 1;
    loop {
        let key = format!("{}{}", INPUT, count);
        let digest = md5::compute(key.as_bytes());
        if format!("{digest:?}").starts_with("00000") {
            return count.to_string();
        }
        count += 1;
    }
}

pub fn part_2() -> String {
    let mut count = 1;
    loop {
        let key = format!("{}{}", INPUT, count);
        let digest = md5::compute(key.as_bytes());
        if format!("{digest:?}").starts_with("000000") {
            return count.to_string();
        }
        count += 1;
    }
}