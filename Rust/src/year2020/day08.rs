static INPUT: &str = include_str!("../../../input/2020/08.txt");

pub fn part_1() -> String {
    p1(INPUT).to_string()
}

fn p1(input: &str) -> isize {
    let code = read_code(input);
    let mut visited = vec![];
    let mut acc = 0;
    let mut pc = 0;
    loop {
        if visited.contains(&pc) {
            break;
        }
        visited.push(pc);
        match code[pc as usize] {
            ("acc", n) => {
                acc += n;
                pc += 1;
            },
            ("jmp", n) => pc += n,
            ("nop", _) => pc += 1,
            (ui, _) => panic!("unknown instruction: {}", ui),
        }
    }
    acc
}

pub fn part_2() -> String {
    p2(INPUT).to_string()
}

fn p2(input: &str) -> isize {
    let code = read_code(input);
    for swap in (0..code.len()).filter(|swap| ["jmp", "nop"].contains(&code[*swap].0)) {
        let mut visited = vec![];
        let mut acc = 0;
        let mut pc = 0;
        loop {
            if visited.contains(&pc) {
                break;
            }
            visited.push(pc);
            match code[pc as usize] {
                ("acc", n) => {
                    acc += n;
                    pc += 1;
                },
                ("jmp", n) => {
                    if pc == swap as isize{
                        pc += 1;
                    } else {
                        pc += n;
                    }
                },
                ("nop", n) => {
                    if pc == swap as isize {
                        pc += n;
                    } else {
                        pc += 1
                    }
                },
                (ui, _) => panic!("unknown instruction: {}", ui),
            }
            if pc == code.len() as isize {
                return acc;
            }
        }
    }
    0
}

fn read_code(input: &str) -> Vec<(&str, isize)> {
    input.lines()
        .map(|line| line.split_once(' ').unwrap())
        .map(|(code, amt)| (code, amt.parse::<isize>().unwrap()))
        .collect::<Vec<_>>()
}

#[cfg(test)]
mod tests {
    use super::{p1, p2};

    const INPUT: &str = r#"nop +0
acc +1
jmp +4
acc +3
jmp -3
acc -99
acc +1
jmp -4
acc +6"#;

    #[test]
    fn part_1() {
        assert_eq!(5, p1(INPUT));
    }

    #[test]
    fn part_2() {
        assert_eq!(8, p2(INPUT));
    }
}