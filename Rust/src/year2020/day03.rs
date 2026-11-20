static INPUT: &str = include_str!("../../../input/2020/03.txt");

pub fn part_1() -> String {
    p1(INPUT).to_string()
}

fn p1(input: &str) -> usize {
    let map = input.lines().map(|line| line.chars().collect::<Vec<_>>()).collect::<Vec<_>>();
    let width = map[0].len();
    (0..map.len()).filter(|y| {
        let x = (y * 3) % width;
        map[*y][x] == '#'
    }).count()
}

pub fn part_2() -> String {
    p2(INPUT).to_string()
}

fn p2(input: &str) -> usize {
    let map = input.lines().map(|line| line.chars().collect::<Vec<_>>()).collect::<Vec<_>>();
    let width = map[0].len();
    let slopes = [(1, 1), (3, 1), (5, 1), (7, 1), (1, 2)];
    slopes.iter().map(|&(sx, sy)| {
        (0..map.len() / sy).filter(|y| {
            let x = (y * sx) % width;
            map[*y * sy][x] == '#'
        }).count()
    }).product()
}

#[cfg(test)]
mod tests {
    use super::{p1, p2};

    const INPUT: &str = r#"..##.......
#...#...#..
.#....#..#.
..#.#...#.#
.#...##..#.
..#.##.....
.#.#.#....#
.#........#
#.##...#...
#...##....#
.#..#...#.#"#;

    #[test]
    fn part_1() {
        assert_eq!(7, p1(INPUT));
    }

    #[test]
    fn part_2() {
        assert_eq!(336, p2(INPUT));
    }
}