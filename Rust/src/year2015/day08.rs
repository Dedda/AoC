static INPUT: &str = include_str!("../../../input/2015/08.txt");

pub fn part_1() -> String {
    let code_length: usize = INPUT.lines().map(|l| l.chars().count()).sum();
    let text_length: usize = INPUT.lines().map(parse_string).map(|l| l.chars().count()).sum();
    (code_length - text_length).to_string()
}

pub fn part_2() -> String {
    let code_length: usize = INPUT.lines().map(|l| l.chars().count()).sum();
    let text_length: usize = INPUT.lines().map(encode_string).map(|l| l.chars().count()).sum();
    (text_length - code_length).to_string()
}

fn parse_string(line: &str) -> String {
    let line = &line[1..line.len() - 1];
    enum ParseState {
        Default,
        Esc,
        Hex(Option<char>),
    }
    let mut mode = ParseState::Default;
    let mut buf = String::new();
    for c in line.chars() {
        match &mode {
            ParseState::Default => {
                if c == '\\' {
                    mode = ParseState::Esc;
                } else {
                    buf.push(c);
                }
            }
            ParseState::Esc => {
                if c == 'x' {
                    mode = ParseState::Hex(None);
                } else if "\\\"".contains(c) {
                    buf.push(c);
                    mode = ParseState::Default;
                }
            }
            ParseState::Hex(hc) => {
                if let Some(some_hc) = hc {
                    let hex = format!("{}{}", some_hc, c);
                    let c = u8::from_str_radix(&hex, 16).unwrap();
                    buf.push(c as char);
                    mode = ParseState::Default;
                } else {
                    mode = ParseState::Hex(Some(c));
                }
            }
        }
    }
    buf
}

fn encode_string(line: &str) -> String {
    let mut buf = String::new();
    for c in line.chars() {
        match c {
            '"' => buf.push_str("\\\""),
            '\\' => buf.push_str("\\\\"),
            _ => buf.push(c),
        }
    }
    format!("\"{}\"", buf)
}