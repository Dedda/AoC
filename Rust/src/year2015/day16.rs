use std::collections::HashMap;
use std::str::FromStr;

static INPUT: &str = include_str!("../../../input/2015/16.txt");
const HINTS: &str = r#"
children: 3
cats: 7
samoyeds: 2
pomeranians: 3
akitas: 0
vizslas: 0
goldfish: 5
trees: 3
cars: 2
perfumes: 1
"#;

pub fn part_1() -> String {
    let hints = hints();
    facts().iter().find(|fact| fact.fulfills_all_1(&hints)).unwrap().number.to_string()
}


pub fn part_2() -> String {
    let hints = hints();
    facts().iter().find(|fact| fact.fulfills_all_2(&hints)).unwrap().number.to_string()
}

fn facts() -> Vec<SueFact> {
    INPUT.lines().map(SueFact::from_str).map(Result::unwrap).collect::<Vec<_>>()
}

fn hints() -> HashMap<String, usize> {
    let mut map = HashMap::new();
    for line in HINTS.lines().filter(|s| !s.is_empty()) {
        let words = line.split(": ").collect::<Vec<_>>();
        map.insert(words[0].to_owned(), words[1].parse::<usize>().unwrap());
    }
    map
}

struct SueFact {
    number: usize,
    facts: HashMap<String, usize>,
}

impl FromStr for SueFact {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let words = s.split(" ")
            .flat_map(|s| s.split(","))
            .flat_map(|s| s.split(':'))
            .filter(|x| !x.is_empty()).collect::<Vec<_>>();
        let number = words[1].parse().unwrap();
        let mut facts = HashMap::new();
        facts.insert(words[2].to_string(), words[3].parse().unwrap());
        facts.insert(words[4].to_string(), words[5].parse().unwrap());
        facts.insert(words[6].to_string(), words[7].parse().unwrap());
        Ok(Self {
            number,
            facts,
        })
    }
}

impl SueFact {
    fn fulfills_all_1(&self, hints: &HashMap<String, usize>) -> bool {
        hints.iter().all(|(key, val)| self.fulfills_one_1(key, val))
    }

    fn fulfills_one_1(&self, category: &str, amount: &usize) -> bool {
        if let Some(c) = self.facts.get(category) {
            c == amount
        } else {
            true
        }
    }

    fn fulfills_all_2(&self, hints: &HashMap<String, usize>) -> bool {
        hints.iter().all(|(key, val)| self.fulfills_one_2(key, val))
    }

    fn fulfills_one_2(&self, category: &str, amount: &usize) -> bool {
        if let Some(c) = self.facts.get(category) {
            if ["cats", "trees"].contains(&category) {
                c > amount
            } else if ["popmeranians", "goldfish"].contains(&category) {
                c < amount
            } else {
                c == amount
            }
        } else {
            true
        }
    }
}