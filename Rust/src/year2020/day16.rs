use std::range::{Range};
use std::str::FromStr;

static INPUT: &str = include_str!("../../../input/2020/16.txt");

pub fn part_1() -> String {
    p1(INPUT).to_string()
}

fn p1(input: &str) -> usize {
    let (rules, rest) = input.split_once("\n\n").unwrap();
    let rules = rules.lines().map(Rule::from_str).collect::<Result<Vec<_>,_>>().unwrap();
    let (_, rest) = rest.split_once("\n\n").unwrap();
    let tickets = read_tickets(rest);
    let invalid = tickets.into_iter().flat_map(|ticket| ticket.0).filter(|value| {
        rules.iter().filter(|r| r.is_valid(value)).count() == 0
    }).collect::<Vec<_>>();
    invalid.iter().map(|x| *x as usize).sum()
}

pub fn part_2() -> String {
    p2(INPUT).to_string()
}

fn p2(input: &str) -> usize {
    let (rules, rest) = input.split_once("\n\n").unwrap();
    let mut rules = rules.lines().map(Rule::from_str).collect::<Result<Vec<_>,_>>().unwrap();
    let (my_ticket, rest) = rest.split_once("\n\n").unwrap();
    let my_ticket = my_ticket.lines().nth(1).unwrap().split(',').map(|i| i.parse::<u16>().unwrap()).collect::<Vec<_>>();
    let tickets = read_tickets(rest);
    let tickets = tickets.into_iter().filter(|ticket| {
        ticket.0.iter().all(|value| rules.iter().any(|r| r.is_valid(value)))
    }).collect::<Vec<_>>();
    let n_columns = tickets[0].0.len();
    let mut indexed = vec![];
    let mut indexes_left = (0..n_columns).collect::<Vec<_>>();
    let mut position = 0;
    while !indexes_left.is_empty() {
        position %= indexes_left.len();
        let current_index = indexes_left[position];
        let valid = rules.iter().enumerate().filter(|(_, rule)| {
            tickets.iter().all(|ticket| rule.is_valid(&ticket.0[current_index])) && rule.is_valid(&my_ticket[current_index])
        }).collect::<Vec<_>>();
        if valid.len() == 1 {
            indexes_left.remove(position);
            indexed.push((valid[0].1.name.clone(), current_index));
            rules.remove(valid[0].0);
        }
        position += 1;
    }
    let indexes = indexed.iter()
        .filter(|(name, _)| name.starts_with("departure"))
        .map(|(_, idx)| idx);
    indexes.map(|idx| my_ticket[*idx] as usize).product()
}

fn read_tickets(text: &str) -> Vec<Ticket> {
    text.lines().skip(1)
        .map(|line| line.split(',')
            .map(|i| i.parse::<u16>().unwrap())
            .collect::<Vec<_>>())
        .map(Ticket)
        .collect::<Vec<_>>()
}

struct Rule {
    name: String,
    ranges: Vec<Range<u16>>
}

impl FromStr for Rule {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (name, ranges) = s.split_once(": ").ok_or_else(|| s.to_string())?;
        let ranges = ranges.split(" or ").map(|range| {
            let (min, max) = range.split_once('-').unwrap();
            (min.parse::<u16>().unwrap()..max.parse::<u16>().unwrap()+1).into()
        }).collect::<Vec<_>>();
        Ok(Self {
            name: name.to_string(),
            ranges,
        })
    }
}

impl Rule {
    fn is_valid(&self, value: &u16) -> bool {
        self.ranges.iter().any(|range| range.contains(value))
    }
}

struct Ticket(Vec<u16>);

#[cfg(test)]
mod tests {
    use super::{p1, p2};

    const INPUT: &str = r#"class: 1-3 or 5-7
row: 6-11 or 33-44
seat: 13-40 or 45-50

your ticket:
7,1,14

nearby tickets:
7,3,47
40,4,50
55,2,20
38,6,12"#;

    #[test]
    fn part_1() {
        assert_eq!(71, p1(INPUT));
    }

    #[test]
    fn part_2() {
        let input = r#"class: 0-1 or 4-19
departure-row: 0-5 or 8-19
departure-seat: 0-13 or 16-19

your ticket:
11,12,13

nearby tickets:
3,9,18
15,1,5
5,14,9"#;
        assert_eq!(11*13, p2(input));
    }
}