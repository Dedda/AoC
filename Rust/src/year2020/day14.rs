use crate::year2020::day14::Instruction::{Mask, Write};
use std::collections::HashMap;

static INPUT: &str = include_str!("../../../input/2020/14.txt");

const MASK_ZEROED: &str = "000000000000000000000000000000000000";

pub fn part_1() -> String {
    p1(INPUT).to_string()
}

fn p1(input: &str) -> usize {
    let instructions = input.lines().map(Instruction::from).collect::<Vec<Instruction>>();
    instructions.iter().fold(Machine {
        mask: MASK_ZEROED.to_string(),
        memory: HashMap::new(),
    }, |mut machine, instruction| {
        machine.run_1(instruction);
        machine
    }).memory.values().sum::<u64>() as usize
}

pub fn part_2() -> String {
    p2(INPUT).to_string()
}

fn p2(input: &str) -> usize {
    let instructions = input.lines().map(Instruction::from).collect::<Vec<Instruction>>();
    instructions.iter().fold(Machine {
        mask: MASK_ZEROED.to_string(),
        memory: HashMap::new(),
    }, |mut machine, instruction| {
        machine.run_2(instruction);
        machine
    }).memory.values().sum::<u64>() as usize
}

struct Machine {
    mask: String,
    memory: HashMap<u64, u64>,
}

impl Machine {
    fn run_1(&mut self, instruction: &Instruction) {
        match instruction {
            Mask(mask) => self.mask = mask.to_string(),
            Write(addr, value) => {
                let value: u64 = self.mask.chars().rev().enumerate().fold(*value, |value, (i, c)| {
                    match c {
                        '0' => {
                            let mask = !(1_u64<<i);
                            value & mask
                        },
                        '1' => {
                            let mask = 1_u64<<i;
                            value | mask
                        }
                        _ => value,
                    }
                });
                self.memory.insert(*addr, value);
            }
        }
    }

    fn run_2(&mut self, instruction: &Instruction) {
        match instruction {
            Mask(mask) => self.mask = mask.to_string(),
            Write(addr, value) => {
                let mut masked_addresses = vec![0_u64];
                let mut address_left = *addr;
                for c in self.mask.chars().rev() {
                    match c {
                        '0' => {
                            let bit = address_left & 1;
                            masked_addresses.iter_mut().for_each(|a| {
                                *a <<= 1;
                                *a |= bit;
                            });
                            address_left >>= 1;
                        },
                        '1' => {
                            masked_addresses.iter_mut().for_each(|a| {
                                *a <<= 1;
                                *a |= 1;
                            });
                            address_left >>= 1;
                        },
                        'X' => {
                            let mut second = masked_addresses.clone();
                            masked_addresses.iter_mut().for_each(|a| {
                                *a <<= 1;
                                *a |= 1;
                            });
                            second.iter_mut().for_each(|a| {
                                *a <<= 1;
                                *a |= 0;
                            });
                            masked_addresses.append(&mut second);
                            address_left >>= 1;
                        }
                        _ => {}
                    }
                }
                for address in masked_addresses {
                    self.memory.insert(address, *value);
                }
            }
        }
    }
}

enum Instruction<'a> {
    Mask(&'a str),
    Write(u64, u64),
}

impl<'a> From<&'a str> for Instruction<'a> {
    fn from(s: &'a str) -> Self {
        let (instr, value) = s.split_once(" = ").unwrap();
        match instr {
            "mask" => Mask(value),
            _ => {
                let address = instr[4..instr.len() - 1].parse().unwrap();
                let value = value.parse::<u64>().unwrap();
                Write(address, value)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{p1, p2};

    const INPUT_1: &str = r#"mask = XXXXXXXXXXXXXXXXXXXXXXXXXXXXX1XXXX0X
mem[8] = 11
mem[7] = 101
mem[8] = 0"#;

    const INPUT_2: &str = r#"mask = 000000000000000000000000000000X1001X
mem[42] = 100
mask = 00000000000000000000000000000000X0XX
mem[26] = 1"#;

    #[test]
    fn part_1() {
        assert_eq!(165, p1(INPUT_1));
    }

    #[test]
    fn part_2() {
        assert_eq!(208, p2(INPUT_2));
    }
}