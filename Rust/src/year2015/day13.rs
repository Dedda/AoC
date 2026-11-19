use std::str::FromStr;

static INPUT: &str = include_str!("../../../input/2015/13.txt");

pub fn part_1() -> String {
    let rules = rules();
    let combinations = combinations(&rules);
    combinations.iter().map(|combination| happiness(combination, &rules)).max().unwrap().to_string()
}

pub fn part_2() -> String {
    let mut rules = rules();
    rules.push(Rule {
        guest: "You".to_string(),
        next_to: "You".to_string(),
        gain: 0,
    });
    let combinations = combinations(&rules);
    combinations.iter().map(|combination| happiness(combination, &rules)).max().unwrap().to_string()
}

fn rules() -> Vec<Rule> {
    INPUT.lines().map(|l| l.parse().unwrap()).collect()
}

fn guests(rules: &[Rule]) -> Vec<String> {
    let mut names = rules.iter().flat_map(|r| vec![r.guest.clone(), r.next_to.clone()]).collect::<Vec<_>>();
    names.sort();
    names.dedup();
    names
}

fn combinations(rules: &[Rule]) -> Vec<Vec<String>> {
    let names = guests(rules);
    combinations_1(&names, vec![])
}

fn combinations_1(names_left: &[String], acc: Vec<String>) -> Vec<Vec<String>> {
    if names_left.is_empty() {
        return vec![acc];
    }
    names_left.iter().flat_map(|name| {
        let new_names = names_left.iter().filter(|n| !n.eq(&name)).cloned().collect::<Vec<_>>();
        let mut acc = acc.clone();
        acc.push(name.clone());
        combinations_1(&new_names, acc)
    }).collect::<Vec<_>>()
}

fn happiness(names: &[String], rules: &[Rule]) -> isize {
    let num = names.len();
    let mut acc = 0;
    for i in num..(num * 2) {
        let name = names.get(i % num).unwrap();
        let left = names.get((i-1) % num).unwrap();
        acc += find_gain(name, left, rules);
        let right = names.get((i+1) % num).unwrap();
        acc += find_gain(name, right, rules);
    }
    acc
}

fn find_gain(guest: &str, next_to: &str, rules: &[Rule]) -> isize {
    if let Some(rule) = rules.iter().find(|rule| rule.guest.eq(guest) && rule.next_to.eq(next_to)) {
        rule.gain
    } else {
        0
    }
}

#[derive(Debug)]
struct Rule {
    guest: String,
    next_to: String,
    gain: isize,
}

impl FromStr for Rule {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let words = s[..s.len() - 1].split(" ").collect::<Vec<_>>();
        let negative = words[2].eq("lose");
        let mut gain = words[3].parse::<isize>().or(Err(()))?;
        if negative {
            gain *= -1;
        }
        Ok(Self {
            guest: words[0].to_string(),
            next_to: words[10].to_string(),
            gain,
        })
    }
}