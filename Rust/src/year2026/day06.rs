use std::collections::{HashMap, HashSet};
use std::ops::Sub;

static INPUT: &str = include_str!("../../../input/2026/06.txt");

pub fn part_1() -> String {
    p1(INPUT).to_string()
}

fn p1(input: &str) -> usize {
    let connections = read_connections(input);
    let corners = connections.iter().filter(|(_, v)| v.len() == 2).collect::<Vec<_>>();
    let first = &corners[0];
    let corners = corners[1..].iter().map(|(k, _)| *k).cloned().collect::<Vec<_>>();
    let edges = find_shortest_to(&connections, *first.0, &corners);
    let middle_corners = corners.iter().filter(|c| edges.iter().any(|e| e.contains(c))).cloned().collect::<Vec<_>>();
    let opposite_corner = corners.iter().find(|c| !middle_corners.contains(c)).unwrap();
    let first_middle = edges[0][edges[0].len()/2];
    let opposite_edges = find_shortest_to(&connections, *opposite_corner, &middle_corners);
    let opposite_edge = opposite_edges.iter().find(|e| !(edges[0].contains(&e[0]) || edges[0].contains(&e[e.len()-1]))).unwrap();
    let opposite_middle = opposite_edge[opposite_edge.len() / 2];
    let center_path = find_shortest_to(&connections, first_middle, &[opposite_middle]).first().unwrap().clone();
    center_path[center_path.len()/2]
}

pub fn part_2() -> String {
    p2(INPUT, [(47, 30), (29, 59), (56, 35)], 2026)
}

fn p2(input: &str, coords_first_three: [(usize, usize);3], needle: usize) -> String {
    let connections = read_connections(input);
    let corners = connections.iter().filter(|(_, v)| v.len() == 2).collect::<Vec<_>>();
    let first = &corners[0];
    let corners = corners[1..].iter().map(|(k, _)| *k).cloned().collect::<Vec<_>>();
    let edges = find_shortest_to(&connections, *first.0, &corners);
    let middle_corners = corners.iter().filter(|c| edges.iter().any(|e| e.contains(c))).cloned().collect::<Vec<_>>();
    let opposite_corner = corners.iter().find(|c| !middle_corners.contains(c)).unwrap();
    let opposite_edges = find_shortest_to(&connections, *opposite_corner, &middle_corners);
    let edge = edges[0].clone();
    let opposite_edge = opposite_edges.iter().find(|o| o.last() != edge.last()).unwrap().iter().rev().cloned().collect::<Vec<_>>();
    let grid = edge.iter().enumerate().map(|(i, start)| find_shortest_to(&connections, *start, &opposite_edge[i..i+1])[0].clone()).collect::<Vec<_>>();
    if let Some((x, y)) = p2_find_needle_in_rotations(&grid, &coords_first_three, needle) {
        return format!("{x},{y}");
    }
    let flipped_grid = flip_up_down(&grid);
    if let Some((x, y)) = p2_find_needle_in_rotations(&flipped_grid, &coords_first_three, needle) {
        return format!("{x},{y}");
    }
    let flipped_grid = flip_left_right(&grid);
    if let Some((x, y)) = p2_find_needle_in_rotations(&flipped_grid, &coords_first_three, needle) {
        return format!("{x},{y}");
    }
    let flipped_grid = flip_left_right(&flip_up_down(&grid));
    if let Some((x, y)) = p2_find_needle_in_rotations(&flipped_grid, &coords_first_three, needle) {
        return format!("{x},{y}");
    }
    String::new()
}

fn read_connections(input: &str) -> HashMap<usize, HashSet<usize>> {
    let mut connections: HashMap<usize, HashSet<usize>> = HashMap::new();
    input.trim().lines().for_each(|line| {
        let (num, connected) = line.split_once('-').unwrap();
        let num = num.parse::<usize>().unwrap();
        let connected = connected.split(",").map(|c| c.parse::<usize>().unwrap()).collect::<HashSet<_>>();
        if let Some(entry) = connections.get_mut(&num) {
            connected.iter().for_each(|c| { (*entry).insert(*c); });
        } else {
            connections.insert(num, connected.clone());
        }
        connected.iter().for_each(|c| {
            if let Some(v) = connections.get_mut(c) {
                v.insert(num);
            } else {
                connections.insert(*c, HashSet::from([num]));
            }
        });
    });
    connections
}

fn find_shortest_to(connections: &HashMap<usize, HashSet<usize>>, start_num: usize, targets: &[usize]) -> Vec<Vec<usize>> {
    let mut paths = vec![vec![start_num]];
    let mut visited = HashSet::new();
    loop {
        paths = paths.iter().flat_map(|path| {
            let start = path.last().unwrap();
            let cons = connections[start].iter().filter(|c| visited.insert(*c));
            cons.map(|c| {
                let mut p = path.clone();
                p.push(*c);
                p
            }).collect::<Vec<_>>()
        }).collect::<Vec<_>>();
        let completed = paths.iter().filter(|path| targets.contains(path.last().unwrap())).cloned().collect::<Vec<_>>();
        if !completed.is_empty() {
            return completed
        }
    }
}

fn find_coords(grid: &[Vec<usize>], needle: usize) -> (usize, usize) {
    for (row, _) in grid.iter().enumerate() {
        for (col, _) in grid[row].iter().enumerate() {
            if grid[row][col] == needle {
                return (col, row);
            }
        }
    }
    panic!("Looking for non existent number in grid.")
}

fn rotate(grid: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let mut rotated = vec![vec![0; grid[0].len()]; grid.len()];
    for row in 0..grid.len() {
        for col in 0..grid[row].len() {
            rotated[col][grid.len()-row-1] = grid[row][col];
        }
    }
    rotated
}

fn flip_up_down(grid: &[Vec<usize>]) -> Vec<Vec<usize>> {
    grid.iter().rev().cloned().collect()
}

fn flip_left_right(grid: &[Vec<usize>]) -> Vec<Vec<usize>> {
    grid.iter().map(|row| row.iter().rev().cloned().collect()).collect()
}

fn p2_find_needle_in_rotations(grid: &[Vec<usize>], coords_first_three: &[(usize, usize);3], needle: usize) -> Option<(usize, usize)> {
    let [one, two, three] = coords_first_three;
    let mut rotated_grid = grid.to_owned();
    for _ in 0..4 {
        let g_one = Point(find_coords(&rotated_grid, 1));
        let offset = (one.0 - g_one.0.0, one.1 - g_one.0.1);
        let g_two = Point(find_coords(&rotated_grid, 2));
        let g_three = Point(find_coords(&rotated_grid, 3));

        if g_two.0.0 + offset.0 == two.0 && g_two.0.1 + offset.1 == two.1 && g_three.0.0 + offset.0 == three.0 && g_three.0.1 + offset.1 == three.1 {
            let (x, y) = find_coords(&rotated_grid, needle);
            return Some((x + offset.0, y + offset.1));
        }
        rotated_grid = rotate(&rotated_grid);
    }
    None
}

#[derive(Debug, Clone, Eq, PartialEq)]
struct Point((usize, usize));

impl Sub for Point {
    type Output = (isize, isize);

    fn sub(self, rhs: Point) -> Self::Output {
        (self.0.0 as isize - rhs.0.0 as isize, self.0.1 as isize - rhs.0.1 as isize)
    }
}

#[cfg(test)]
mod tests {
    use super::{p1, p2, rotate};

    const INPUT: &str = r#"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"#;

    #[test]
    fn part_1() {
        assert_eq!(6, p1(INPUT));
    }

    #[test]
    fn part_2() {
        assert_eq!("12,22", p2(INPUT, [(11, 20), (10, 22), (12, 20)], 7));
    }

    #[test]
    fn test_rotate() {
        let g = [vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]];
        let r = [vec![7, 4, 1], vec![8, 5, 2], vec![9, 6, 3]];
        assert_eq!(rotate(&g), r);
    }
}