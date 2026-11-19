use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Mutex;
use lazy_static::lazy_static;

static INPUT: &str = include_str!("../../../input/2015/07.txt");

lazy_static! {
    static ref CACHE: Mutex<HashMap<Varname, u16>> = Mutex::new(HashMap::new());
}

pub fn part_1() -> String {
    let wirebox = Wirebox::from_str(INPUT).unwrap();
    resolve_1(&['a', '\0'], &wirebox).to_string()
}

fn resolve_1(var: &Varname, wirebox: &Wirebox) -> u16 {
    {
        if let Some(v) = CACHE.lock().unwrap().get(var).copied() {
            return v;
        }
    }
    let cmd = wirebox.commands.iter().filter(|c| c.dst.eq(var)).collect::<Vec<_>>()[0];
    match &cmd.cmd {
        CommandType::Assign(Src::Value(value)) => {
            CACHE.lock().unwrap().insert(*var, *value);
            *value
        },
        CommandType::Assign(src) => {
            let value = resolve_src_1(src, wirebox);
            CACHE.lock().unwrap().insert(*var, value);
            value
        },
        CommandType::And(a, b) => {
            let a = resolve_src_1(a, wirebox);
            let b = resolve_src_1(b, wirebox);
            let value = a & b;
            CACHE.lock().unwrap().insert(*var, value);
            value
        }
        CommandType::Or(a, b) => {
            let a = resolve_src_1(a, wirebox);
            let b = resolve_src_1(b, wirebox);
            let value = a | b;
            CACHE.lock().unwrap().insert(*var, value);
            value
        }
        CommandType::LShift(a, amount) => {
            let a = resolve_src_1(a, wirebox);
            let value = a << amount;
            CACHE.lock().unwrap().insert(*var, value);
            value
        }
        CommandType::RShift(a, amount) => {
            let a = resolve_src_1(a, wirebox);
            let value = a >> amount;
            CACHE.lock().unwrap().insert(*var, value);
            value
        }
        CommandType::Not(a) => {
            let a = resolve_src_1(a, wirebox);
            !a
        }
    }
}

fn resolve_src_1(src: &Src, wirebox: &Wirebox) -> u16 {
    match src {
        Src::Value(val) => *val,
        Src::Var(name) => resolve_1(name, wirebox),
    }
}

pub fn part_2() -> String {
    CACHE.lock().unwrap().clear();
    let wirebox = Wirebox::from_str(INPUT).unwrap();
    let a = resolve_1(&['a', '\0'], &wirebox);
    CACHE.lock().unwrap().clear();
    CACHE.lock().unwrap().insert(['b', '\0'], a);
    let wirebox = Wirebox::from_str(INPUT).unwrap();
    resolve_1(&['a', '\0'], &wirebox).to_string()
}

type Varname = [char; 2];

struct Wirebox {
    commands: Vec<Command>,
}

impl FromStr for Wirebox {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let commands = s.lines()
            .map(Command::from_str)
            .map(Result::unwrap)
            .collect();
        Ok(Self {
            commands,
        })
    }
}

enum Src {
    Value(u16),
    Var(Varname),
}

enum CommandType {
    Assign(Src),
    And(Src, Src),
    Or(Src, Src),
    LShift(Src, u8),
    RShift(Src, u8),
    Not(Src),
}

struct Command {
    dst: Varname,
    cmd: CommandType,
}

impl FromStr for Command {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts = s.split(" -> ").collect::<Vec<_>>();
        let dst = varname_from_str(parts[1])?;
        Ok(Self { dst, cmd: CommandType::from_str(parts[0])? })
    }
}

impl FromStr for CommandType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts = s.split(" ").collect::<Vec<_>>();
        if parts.len() == 1 {
            return Ok(CommandType::Assign(parts[0].parse()?));
        }
        if parts[0] == "NOT" {
            return Ok(CommandType::Not(parts[1].parse()?));
        }
        if parts[1] == "AND" {
            return Ok(CommandType::And(parts[0].parse()?, parts[2].parse()?));
        }
        if parts[1] == "OR" {
            return Ok(CommandType::Or(parts[0].parse()?, parts[2].parse()?));
        }
        if parts[1] == "LSHIFT" {
            return Ok(CommandType::LShift(parts[0].parse()?, parts[2].parse().expect("L Expected number")));
        }
        if parts[1] == "RSHIFT" {
            return Ok(CommandType::RShift(parts[0].parse()?, parts[2].parse().expect("R Expected number")));
        }
        Err(())
    }
}

impl FromStr for Src {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.chars().all(char::is_numeric) {
            Ok(Src::Value(s.parse().unwrap()))
        } else {
            Ok(Src::Var(varname_from_str(s)?))
        }
    }
}

fn varname_from_str(s: &str) -> Result<Varname, ()>{
    let chars = s.chars().collect::<Vec<_>>();
    let mut varname = ['\0'; 2];
    varname[0] = chars[0];
    if chars.len() > 1 {
        varname[1] = chars[1];
    }
    Ok(varname)
}