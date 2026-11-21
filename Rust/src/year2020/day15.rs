use std::collections::HashMap;

static INPUT: &str = include_str!("../../../input/2020/15.txt");

pub fn part_1() -> String {
    p1(INPUT).to_string()
}

fn p1(input: &str) -> usize {
    let mut numbers = read_numbers(input);
    let mut counters = vec![];
    counters.append(&mut numbers);
    *(counters.len()..2020).fold(counters, |mut acc, turn| {
        let last_spoken = acc.last().unwrap();
        if let Some((idx, _)) = acc[..acc.len()-1].iter().enumerate().rfind(|&(_, &x)| x == *last_spoken) {
            let diff = turn - idx - 1;
            acc.push(diff);
        } else {
            acc.push(0)
        }
        acc
    }).last().unwrap()
}

pub fn part_2() -> String {
    p2(INPUT).to_string()
}

fn p2(input: &str) -> usize {
    let numbers = read_numbers(input);
    let last_spoken = *numbers.last().unwrap();
    let numbers = numbers.into_iter()
        .zip(1..)
        .map(|(num, idx)| (num, Entry {
            last_spoken: idx,
            last_last_spoken: 0,
        }))
        .collect::<HashMap<usize, Entry>>();
    (numbers.len()..30000000).fold((numbers, last_spoken), |(mut acc, last_spoken), turn| {
        let turn = turn + 1;
        let next_number = if let Some(entry) = acc.get(&last_spoken) && entry.last_last_spoken > 0 {
            entry.last_spoken - entry.last_last_spoken
        } else {
            0
        };
        if let Some(entry) = acc.get_mut(&next_number) {
            entry.last_last_spoken = entry.last_spoken;
            entry.last_spoken = turn;
        } else {
            acc.insert(next_number, Entry {
                last_spoken: turn,
                last_last_spoken: 0,
            });
        }
        (acc, next_number)
    }).1
}

fn read_numbers(input: &str) -> Vec<usize> {
    input.trim().split(',').map(|x| {
        x.parse::<usize>().unwrap()
    }).collect::<Vec<usize>>()
}

struct Entry {
    last_spoken: usize,
    last_last_spoken: usize,
}

#[cfg(test)]
mod tests {
    use super::{p1, p2};

    const INPUT: &str = r#"0,3,6"#;

    #[test]
    fn part_1() {
        assert_eq!(436, p1(INPUT));
    }

    #[test]
    fn part_2() {
        assert_eq!(175594, p2(INPUT));
    }
}