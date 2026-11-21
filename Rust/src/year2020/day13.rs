static INPUT: &str = include_str!("../../../input/2020/13.txt");

pub fn part_1() -> String {
    p1(INPUT).to_string()
}

fn p1(input: &str) -> usize {
    let mut lines = input.lines();
    let departure: usize = lines.next().unwrap().parse().unwrap();
    let bus_lines = lines.next().unwrap()
        .split(',')
        .filter(|s| *s != "x")
        .map(|s| s.parse::<usize>().unwrap());
    bus_lines.map(|line| {
        let waiting_time = line - (departure % line);
        (line, waiting_time)
    }).min_by(|(_, a), (_, b)| a.cmp(b))
    .map(|(line, score)| score * line)
    .unwrap()
}

pub fn part_2() -> String {
    p2(INPUT).to_string()
}

fn p2(input: &str) -> usize {
    let mut lines = input.lines().skip(1);
    let bus_lines = lines.next().unwrap()
        .split(',')
        .enumerate()
        .filter(|(_, s)| *s != "x")
        .map(|(i, s)| {
            let line = s.parse::<usize>().unwrap();
            (line, (line - (i % line)) % line)
        })
        .collect::<Vec<_>>();
    let step_size = bus_lines.iter().map(|(line, _)| line).product::<usize>();
    let ns = bus_lines.iter().map(|(line, _)| step_size / line).collect::<Vec<_>>();
    let xs = bus_lines.iter().zip(ns.iter()).map(|((line, _), n)| {
        (1..=*line).find(|x| (x * n) % line == 1).unwrap()
    })
        .collect::<Vec<_>>();
    let safe = xs.iter()
        .zip(ns.iter())
        .zip(bus_lines.iter())
        .map(|((x, n), (_, offset))| x * n * offset)
        .sum::<usize>();
    safe % step_size
}

#[cfg(test)]
mod tests {
    use super::{p1, p2};

    const INPUT: &str = r#"939
7,13,x,x,59,x,31,19"#;

    const INPUT2: &str = r#"939
67,x,7,59,61"#;

    const INPUT3: &str = r#"0
17,x,13,19"#;

    #[test]
    fn part_1() {
        assert_eq!(295, p1(INPUT));
    }

    #[test]
    fn part_2() {
        assert_eq!(1068781, p2(INPUT));
        assert_eq!(779210, p2(INPUT2));
        assert_eq!(3417, p2(INPUT3));
    }
}