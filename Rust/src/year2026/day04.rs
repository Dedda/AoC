static INPUT: &str = include_str!("../../../input/2026/04.txt");

pub fn part_1() -> String {
    p1(INPUT).to_string()
}

fn p1(input: &str) -> usize {
    input.trim().lines().map(find_least_commands).sum()
}

pub fn part_2() -> String {
    p2(INPUT).to_string()
}

fn p2(input: &str) -> usize {
    let input = input.trim().lines().collect::<String>();
    find_least_commands(&input)
}

fn find_least_commands(line: &str) -> usize {
    (1..=line.len()).find(|mod_length| {
        let mut pattern_chars: Vec<Option<char>> = vec![None;*mod_length];
        for (i, c) in line.chars().enumerate() {
            let c = if c == '?' { None } else { Some(c) };
            let prev = pattern_chars[i % mod_length];
            if prev.is_none() {
                pattern_chars[i % mod_length] = c;
            } else if c.is_some() && prev != c{
                return false;
            }
        }
        return true;
    }).unwrap()
}

#[cfg(test)]
mod tests {
    use super::{p1, p2};

    const INPUT: &str = r#"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"#;

    const INPUT_2: &str = r#"rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r"#;

    #[test]
    fn part_1() {
        assert_eq!(16, p1(INPUT));
    }

    #[test]
    fn part_2() {
        assert_eq!(16, p2(INPUT_2));
    }
}