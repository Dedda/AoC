static INPUT: &str = include_str!("../../../input/2015/03.txt");

pub fn part_1() -> String {
    let mut houses: Vec<(isize, isize)> = vec![];
    let mut position: (isize, isize) = (0, 0);
    for c in INPUT.chars() {
        houses.push(position);
        match c {
            '>' => position.1 += 1,
            '<' => position.1 -= 1,
            '^' => position.0 += 1,
            'v' => position.0 -= 1,
            _ => {}
        }
    }
    houses.sort();
    houses.dedup();
    houses.len().to_string()
}

pub fn part_2() -> String {
    let mut houses: Vec<(isize, isize)> = vec![];
    let mut positions: [(isize, isize);2] = [(0, 0);2];
    let mut santa = 0;
    for c in INPUT.chars() {
        houses.push(positions[santa]);
        match c {
            '>' => positions[santa].1 += 1,
            '<' => positions[santa].1 -= 1,
            '^' => positions[santa].0 += 1,
            'v' => positions[santa].0 -= 1,
            _ => {}
        }
        santa = (santa + 1) % 2;
    }
    houses.sort();
    houses.dedup();
    houses.len().to_string()
}