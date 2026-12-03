use std::cmp::max;
use itertools::Itertools;
use crate::util;

static INPUT: &str = include_str!("../../../input/2026/03.txt");

pub fn part_1() -> String {
    p1(INPUT).to_string()
}

fn p1(input: &str) -> usize {
    let forest = util::read_2d_char_vec(input);
    let size = forest.len();
    (0..size-1).cartesian_product(0..size-1).flat_map(|(x1, y1)| {
        (1..size - max(x1, y1)).map(move |s| {
            (x1, y1, x1 + s, y1 + s)
        })
    })
        .filter(|(x1, y1, x2, y2)| {
            forest[*y1][*x1] == '#' && forest[*y2][*x2] == '#' && forest[*y1][*x2] == '#' && forest[*y2][*x1] == '#'
        })
        // .sorted()
        // .dedup()
        .count()
}

pub fn part_2() -> String {
    p2(INPUT).to_string()
}

fn p2(input: &str) -> usize {
    let forest = util::read_2d_char_vec(input);
    let size = forest.len();
    (0..size-1).cartesian_product(0..size-1).flat_map(|(x1, y1)| {
        let max_area_size = size - max(x1, y1);
        (1..max_area_size).flat_map(move |area_size| {
            (0..area_size).map(move |offset| {
                vec![
                    (x1 + offset, y1),
                    (x1 + area_size, y1 + offset),
                    (x1 + area_size - offset, y1 + area_size),
                    (x1, y1 + area_size - offset),
                ]
            })
        })
    })
    .filter(|point| {
        point.iter().all(|(x, y)| {
            forest[*y][*x] == '#'
        })
    }).count()
}

#[cfg(test)]
mod tests {
    use super::{p1, p2};

    const INPUT: &str = r#"#.#.#
.....
#.#.#
.....
#.#.#"#;

    #[test]
    fn part_1() {
        assert_eq!(5, p1(INPUT));
    }

    #[test]
    fn part_2() {
        assert_eq!(6, p2(INPUT));
    }
}