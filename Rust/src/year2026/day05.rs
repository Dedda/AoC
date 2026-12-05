use std::collections::HashSet;
use itertools::Itertools;

static INPUT: &str = include_str!("../../../input/2026/05.txt");

pub fn part_1() -> String {
    p1(INPUT).to_string()
}

fn p1(input: &str) -> usize {
    let btns = read_buttons(input);
    let combis = (0..btns.len())
            .cartesian_product(0..btns.len())
            .cartesian_product(0..btns.len())
        .map(|((a, b), c)| {
            [&btns[a], &btns[b], &btns[c]].iter().fold("0".to_string(), |acc, btn| {
                if acc.is_empty() {
                    return acc;
                }
                btn.apply(&acc)
            })
        }).collect::<HashSet<String>>();
    combis.iter().filter(|c| !c.is_empty()).map(|c| c.parse::<usize>().unwrap()).sum()
}

pub fn part_2() -> String {
    p2(INPUT).to_string()
}

fn p2(input: &str) -> usize {
    let btns = read_buttons(input);
    let mut combis: HashSet<String> = HashSet::new();
    combis.insert("0".to_string());
    let mut this_round: HashSet<String> = HashSet::new();
    loop {
        let mut added = false;
        for num in combis.iter() {
            for btn in &btns {
                let new_num = btn.apply(num);
                if new_num.is_empty() {
                    continue;
                }
                if new_num.len() > 4 {
                    continue;
                }
                this_round.insert(new_num);
            }
        }
        for num in &this_round {
            if !combis.contains(num) {
                combis.insert(num.clone());
                added = true;
            }
        }
        if !added {
            break;
        }
    }
    combis.iter().filter(|c| !c.is_empty()).map(|c| c.parse::<usize>().unwrap()).sum()
}

fn read_buttons(input: &str) -> Vec<Button>{
    input.trim().split_ascii_whitespace().map(Button::from).collect()
}

enum Button {
    Number(String),
    Mul(usize),
    Div(usize),
    AToB(String, String),
    Oct,
    Bksp,
}

impl From<&str> for Button {
    fn from(text: &str) -> Self {
        let text = &text[1..text.len() - 1];
        if text.chars().all(|c| c.is_ascii_digit()) {
            return Button::Number(text.into());
        }
        if text[0..1] == *"*" {
            return Button::Mul(text[1..].parse().unwrap());
        }
        if text[0..1] == *"/" {
            return Button::Div(text[1..].parse().unwrap());
        }
        if text == "oct" {
            return Button::Oct;
        }
        if text == "bksp" {
            return Button::Bksp;
        }
        if let Some((left, right)) = text.split_once("->") {
            return Button::AToB(left.into(), right.into());
        }
        panic!("Unknown button: {}", text);
    }
}

impl Button {
    fn apply(&self, input: &str) -> String {
        match self {
            Button::Number(n) => {
                if input == "0" {
                    n.to_string()
                } else {
                    format!("{input}{n}")
                }
            },
            Button::Mul(n) => {
                let num = input.parse::<usize>().unwrap();
                format!("{}", num * n)
            },
            Button::Div(n) => {
                let num = input.parse::<usize>().unwrap();
                format!("{}", num / n)
            },
            Button::AToB(a, b) => input.replace(a, b),
            Button::Oct => {
                let num = input.parse::<usize>().unwrap();
                format!("{num:o}")
            },
            Button::Bksp => input[0..input.len() - 1].into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{p1, p2};

    const INPUT: &str = r#"[9] [*9] [/2] [1->9] [oct] [bksp]"#;

    #[test]
    fn part_1() {
        assert_eq!(4268, p1(INPUT));
    }

    #[test]
    fn part_2() {
        assert_eq!(35332647, p2(INPUT));
    }
}