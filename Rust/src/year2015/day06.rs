use std::cmp::max;
use std::str::FromStr;
use crate::year2015::day06::CmdType::{Off, On, Toggle};

static INPUT: &str = include_str!("../../../input/2015/06.txt");

pub fn part_1() -> String {
    let mut lights = [[false;1000];1000];
    for cmd in INPUT.lines().map(Command::from_str).map(Result::unwrap) {
        for col in lights.iter_mut().take(cmd.to.0 + 1).skip(cmd.from.0) {
            for light in col.iter_mut().take(cmd.to.1 + 1).skip(cmd.from.1) {
                *light = match cmd.cmd {
                    On => true,
                    Off => false,
                    Toggle => !*light,
                }
            }
        }
    }
    lights.iter().flatten().filter(|x| **x).count().to_string()
}

pub fn part_2() -> String {
    let mut lights = [[0;1000];1000];
    for cmd in INPUT.lines().map(Command::from_str).map(Result::unwrap) {
        for col in lights.iter_mut().take(cmd.to.0 + 1).skip(cmd.from.0) {
            for light in col.iter_mut().take(cmd.to.1 + 1).skip(cmd.from.1) {
                *light = match cmd.cmd {
                    On => *light + 1,
                    Off => max(1, *light) - 1,
                    Toggle => *light + 2,
                }
            }
        }
    }
    lights.iter().flatten().sum::<i32>().to_string()
}

enum CmdType {
    On,
    Off,
    Toggle,
}

struct Command {
    cmd: CmdType,
    from: (usize, usize),
    to: (usize, usize),
}

impl Command {
    fn new(cmd: CmdType, from: (usize, usize), to: (usize, usize)) -> Self {
        Self {
            cmd,
            from,
            to,
        }
    }
}

impl FromStr for Command {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {

        let parse_pair = |s: &str| {
            let parts = s.split(',').collect::<Vec<_>>();
            (parts[0].parse::<usize>().expect("invalid x"), parts[1].parse::<usize>().expect("invalid y"))
        };
        let div = s.find(" through ").expect("`through` expected");
        Ok(match &s[..7] {
            "turn on" => Command::new(On, parse_pair(&s[8..div]), parse_pair(&s[div+9..])),
            "turn of" => Command::new(Off, parse_pair(&s[9..div]), parse_pair(&s[div+9..])),
            "toggle " => Command::new(Toggle, parse_pair(&s[7..div]), parse_pair(&s[div+9..])),
            _ => panic!("Invalid command"),
        })
    }
}