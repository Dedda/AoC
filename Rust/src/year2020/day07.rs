use std::collections::HashMap;
use std::str::FromStr;

static INPUT: &str = include_str!("../../../input/2020/07.txt");

pub fn part_1() -> String {
    p1(INPUT).to_string()
}

fn p1(input: &str) -> usize {
    let ruleset = read_rules(input);
    ruleset.values().filter(|rules| {
        let mut colors = rules.iter().map(|(_, color)| *color).collect::<Vec<_>>();
        while let Some(color) = colors.pop() {
            if color == "shiny gold" {
                return true;
            }
            for (_, new_color) in ruleset.get(color).unwrap().iter() {
                colors.push(new_color);
            }
        }
        false
    }).count()
}

pub fn part_2() -> String {
    p2(INPUT).to_string()
}

fn p2(input: &str) -> usize {
    let ruleset = read_rules(input);
    let mut counter = 0;
    let mut colors = vec![(1, "shiny gold")];
    while let Some((num, color)) = colors.pop() {
        for (n, c) in ruleset.get(color).unwrap() {
            counter += n * num;
            colors.push((n * num, c));
        }
        if colors.is_empty() {
            break;
        }
    }
    counter
}

fn read_rules(input: &str) -> HashMap<String, Vec<(usize, &str)>> {
    input.lines()
        .map(|line| {
            let (color, rules) = line.split_once(" bags contain ").unwrap();
            let rules = if rules.starts_with("no other bags.") {
                vec![]
            } else {
                rules.split(", ").map(|rule| {
                    let (amount, rest) = rule.split_once(' ').unwrap();
                    let (color, _) = rest.rsplit_once(" bag").unwrap();
                    (usize::from_str(amount).unwrap(), color)
                }).collect()
            };
            (color.to_owned(), rules)
        }).collect::<HashMap<String, Vec<(usize, &str)>>>()
}

#[cfg(test)]
mod tests {
    use super::{p1, p2};

    const INPUT: &str = r#"light red bags contain 1 bright white bag, 2 muted yellow bags.
dark orange bags contain 3 bright white bags, 4 muted yellow bags.
bright white bags contain 1 shiny gold bag.
muted yellow bags contain 2 shiny gold bags, 9 faded blue bags.
shiny gold bags contain 1 dark olive bag, 2 vibrant plum bags.
dark olive bags contain 3 faded blue bags, 4 dotted black bags.
vibrant plum bags contain 5 faded blue bags, 6 dotted black bags.
faded blue bags contain no other bags.
dotted black bags contain no other bags."#;

    #[test]
    fn part_1() {
        assert_eq!(4, p1(INPUT));
    }

    #[test]
    fn part_2() {
        assert_eq!(32, p2(INPUT));
        assert_eq!(126, p2(r#"shiny gold bags contain 2 dark red bags.
dark red bags contain 2 dark orange bags.
dark orange bags contain 2 dark yellow bags.
dark yellow bags contain 2 dark green bags.
dark green bags contain 2 dark blue bags.
dark blue bags contain 2 dark violet bags.
dark violet bags contain no other bags."#));
    }
}