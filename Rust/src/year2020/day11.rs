use itertools::Itertools;

static INPUT: &str = include_str!("../../../input/2020/11.txt");

pub fn part_1() -> String {
    p1(INPUT).to_string()
}

fn p1(input: &str) -> usize {
    let mut map = input.lines().map(|line| line.chars().collect::<Vec<_>>()).collect::<Vec<_>>();
    loop {
        let new = iterate_1(&map);
        if maps_equal(&new, &map) {
            break;
        }
        map = new;
    }
    map.iter().flat_map(|row| row.iter().filter(|&&c| c == '#')).count()
}

fn iterate_1(map: &[Vec<char>]) -> Vec<Vec<char>> {
    let width = map[0].len();
    let height = map.len();
    let mut new_map = vec![vec!['.'; width]; height];
    for x in 0..width {
        for y in 0..height {
            let seat = map[y][x];
            let occupied = occupied_neighbours(x, y, map);
            new_map[y][x] = match seat {
                'L' => if occupied == 0 {
                    '#'
                } else {
                    'L'
                },
                '#' => if occupied >= 4 {
                    'L'
                } else {
                    '#'
                },
                c => c,
            }
        }
    }
    new_map
}

fn maps_equal(map1: &[Vec<char>], map2: &[Vec<char>]) -> bool {
    map1.iter().zip(map2.iter()).all(|(row1, row2)| row1.iter().zip(row2).all(|(row1, row2)| row1 == row2))
}

fn occupied_neighbours(x: usize, y: usize, map: &[Vec<char>]) -> usize {
    let width = map[0].len();
    let height = map.len();
    (-1..=1).cartesian_product(-1..=1)
        .filter(|(x, y)| *x != 0 || *y != 0)
        .map(|(dx, dy)| (dx + x as isize, dy + y as isize))
        .filter(|(dx, dy)| *dx >= 0 && *dy >= 0)
        .filter(|(dx, dy)| *dx < width as isize && *dy < height as isize)
        .filter(|(dx, dy)| map[*dy as usize][*dx as usize] == '#')
        .count()
}

pub fn part_2() -> String {
    p2(INPUT).to_string()
}

fn p2(input: &str) -> usize {
    let mut map = input.lines().map(|line| line.chars().collect::<Vec<_>>()).collect::<Vec<_>>();
    loop {
        let new = iterate_2(&map);
        // print(&new);
        // println!();
        if maps_equal(&new, &map) {
            break;
        }
        map = new;
    }
    map.iter().flat_map(|row| row.iter().filter(|&&c| c == '#')).count()
}

fn iterate_2(map: &[Vec<char>]) -> Vec<Vec<char>> {
    let width = map[0].len();
    let height = map.len();
    let mut new_map = vec![vec!['.'; width]; height];
    for x in 0..width {
        for y in 0..height {
            let seat = map[y][x];
            let occupied = occupied_directions(x, y, map);
            new_map[y][x] = match seat {
                'L' => if occupied == 0 {
                    '#'
                } else {
                    'L'
                },
                '#' => if occupied >= 5 {
                    'L'
                } else {
                    '#'
                },
                c => c,
            }
        }
    }
    new_map
}

fn occupied_directions(x: usize, y: usize, map: &[Vec<char>]) -> usize {
    let width = map[0].len() as isize;
    let height = map.len() as isize;
    (-1..=1).cartesian_product(-1..=1)
        .filter(|(x, y)| *x != 0 || *y != 0)
        .filter(|(dx, dy)| {
            let mut nx = x as isize + dx;
            let mut ny = y as isize + dy;
            while nx >= 0 && ny >= 0 && nx < width && ny < height {
                let seat = map[ny as usize][nx as usize];
                if seat == '#' {
                    return true;
                }
                if seat == 'L' {
                    return false;
                }
                nx += dx;
                ny += dy;
            }
            false
        })
        .count()
}

#[cfg(test)]
mod tests {
    use super::{p1, p2};

    const INPUT: &str = r#"L.LL.LL.LL
LLLLLLL.LL
L.L.L..L..
LLLL.LL.LL
L.LL.LL.LL
L.LLLLL.LL
..L.L.....
LLLLLLLLLL
L.LLLLLL.L
L.LLLLL.LL"#;

    #[test]
    fn part_1() {
        assert_eq!(37, p1(INPUT));
    }

    #[test]
    fn part_2() {

        assert_eq!(26, p2(INPUT));
    }
}