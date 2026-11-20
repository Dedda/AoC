static INPUT: &str = include_str!("../../../input/2020/04.txt");

pub fn part_1() -> String {
    p1(INPUT).to_string()
}

fn p1(input: &str) -> usize {
    let required = ["byr", "iyr", "eyr", "hgt", "hcl", "ecl", "pid"];
    input.split("\n\n").map(|pptext|
        pptext.split_whitespace().map(|data| data.split_once(':').unwrap().0).collect::<Vec<_>>()
    ).filter(|fields| required.iter().all(|required| fields.contains(required)))
        .count()
}

pub fn part_2() -> String {
    p2(INPUT).to_string()
}

fn p2(input: &str) -> usize {
    let required = ["byr", "iyr", "eyr", "hgt", "hcl", "ecl", "pid"];
    input.split("\n\n").map(|pptext|
        pptext.split_whitespace()
            .map(|data| data.split_once(':').unwrap())
            .collect::<Vec<_>>())
        .filter(|fields| required.iter()
            .all(|required| fields.iter()
                .map(|f| f.0)
                .any(|f| f.eq(*required))))
        .filter(|fields| fields.iter().all(|(field, value)| {
            match *field {
                "byr" => value.parse::<u16>().map(|b| (1920..=2002).contains(&b)).unwrap_or(false),
                "iyr" => value.parse::<u16>().map(|b| (2010..=2020).contains(&b)).unwrap_or(false),
                "eyr" => value.parse::<u16>().map(|b| (2020..=2030).contains(&b)).unwrap_or(false),
                "hgt" => {
                    if value.len() < 3 {
                        return false;
                    }
                    let Ok(num) = value[..value.len() - 2].parse::<usize>() else {
                        return false;
                    };
                    match &value[value.len()-2..] {
                        "cm" => (150..=193).contains(&num),
                        "in" => (59..=76).contains(&num),
                        _ => false
                    }
                },
                "hcl" => value.starts_with('#') && value.len() == 7 && value[1..].chars().all(|c| c.is_ascii_hexdigit()),
                "ecl" => ["amb", "blu", "brn", "gry", "grn", "hzl", "oth"].contains(value),
                "pid" => value.len() == 9 && value.chars().all(|c| c.is_numeric()),
                _ => true,
            }
        }))
        .count()
}

#[cfg(test)]
mod tests {
    use super::{p1, p2};

    const INPUT: &str = r#"ecl:gry pid:860033327 eyr:2020 hcl:#fffffd
byr:1937 iyr:2017 cid:147 hgt:183cm

iyr:2013 ecl:amb cid:350 eyr:2023 pid:028048884
hcl:#cfa07d byr:1929

hcl:#ae17e1 iyr:2013
eyr:2024
ecl:brn pid:760753108 byr:1931
hgt:179cm

hcl:#cfa07d eyr:2025 pid:166559648
iyr:2011 ecl:brn hgt:59in"#;

    #[test]
    fn part_1() {
        assert_eq!(2, p1(INPUT));
    }

    #[test]
    fn part_2() {
        assert_eq!(2, p2(INPUT));
    }
}