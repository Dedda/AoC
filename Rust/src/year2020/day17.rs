use itertools::Itertools;

static INPUT: &str = include_str!("../../../input/2020/17.txt");

pub fn part_1() -> String {
    p1(INPUT).to_string()
}

fn p1(input: &str) -> usize {
    let world_size = 20;
    let mut world = World3D::new(world_size);
    let start = input.lines().map(|line| line.chars().map(|c| c == '#').collect::<Vec<_>>()).collect::<Vec<_>>();
    let start_width = start[0].len();
    let start_height = start.len();
    let start_offset_x = world_size / 2 - start_width / 2;
    let start_offset_y = world_size / 2 - start_height / 2;
    let start_offset_z = world_size / 2;
    start.iter().enumerate().for_each(|(y, row)|
        row.iter().enumerate().for_each(|(x, value)| {
            world.set(start_offset_x + x, start_offset_y + y, start_offset_z, *value);
        })
    );
    // world.tick_1();
    (0..6).for_each(|_| {
        world.tick();
    });
    world.data.iter().flatten().flatten().filter(|c| **c).count()
}

pub fn part_2() -> String {
    p2(INPUT).to_string()
}

fn p2(input: &str) -> usize {
    let world_size = 20;
    let mut world = World4D::new(world_size);
    let start = input.lines().map(|line| line.chars().map(|c| c == '#').collect::<Vec<_>>()).collect::<Vec<_>>();
    let start_width = start[0].len();
    let start_height = start.len();
    let start_offset_x = world_size / 2 - start_width / 2;
    let start_offset_y = world_size / 2 - start_height / 2;
    let start_offset_z = world_size / 2;
    let start_offset_w = world_size / 2;
    start.iter().enumerate().for_each(|(y, row)|
        row.iter().enumerate().for_each(|(x, value)| {
            world.set(start_offset_x + x, start_offset_y + y, start_offset_z, start_offset_w, *value);
        })
    );
    (0..6).for_each(|_| {
        world.tick();
    });
    world.data.iter().flatten().flatten().flatten().filter(|c| **c).count()
}

struct World3D {
    data: Vec<Vec<Vec<bool>>>,
}

impl World3D {
    fn new(size: usize) -> Self {
        Self {
            data: vec![vec![vec![false; size]; size]; size],
        }
    }

    fn set(&mut self, x: usize, y: usize, z: usize, val: bool) {
        self.data[z][y][x] = val;
    }

    fn tick(&mut self) {
        let old_data = self.data.clone();
        let size = self.data.len();
        (0..size).cartesian_product(0..size).cartesian_product(0..size)
            .map(|((x, y), z)| (x, y, z))
            .for_each(|(x, y, z)| {
                let neighbors = neighbors_3d(x, y, z, size);
                let neighbors = neighbors.iter().filter(|(nx, ny, nz)| {
                    old_data[*nz][*ny][*nx]
                }).count();
                self.data[z][y][x] = if old_data[z][y][x] {
                    neighbors == 2 || neighbors == 3
                } else {
                    neighbors == 3
                };
            });
    }
}

fn neighbors_3d(x: usize, y: usize, z: usize, size: usize) -> Vec<(usize, usize, usize)> {
    (-1..=1).cartesian_product(-1..=1).cartesian_product(-1..=1)
        .map(|((x, y), z)| (x, y, z))
        .filter(|(x, y, z)| *x != 0 || *y != 0 || *z != 0)
        .map(|(nx, ny, nz)| (nx + (x as isize), ny + (y as isize), nz + (z as isize)))
        .filter(|&(nx, ny, nz)| nx >= 0 && ny >= 0 && nz >= 0)
        .map(|(nx, ny, nz)| (nx as usize, ny as usize, nz as usize))
        .filter(|&(nx, ny, nz)| nx < size && ny < size && nz < size)
        .collect()
}


struct World4D {
    data: Vec<Vec<Vec<Vec<bool>>>>,
}

impl World4D {
    fn new(size: usize) -> Self {
        Self {
            data: vec![vec![vec![vec![false; size]; size]; size]; size],
        }
    }

    fn set(&mut self, x: usize, y: usize, z: usize, w: usize, val: bool) {
        self.data[w][z][y][x] = val;
    }

    fn tick(&mut self) {
        let old_data = self.data.clone();
        let size = self.data.len();
        (0..size).cartesian_product(0..size).cartesian_product(0..size).cartesian_product(0..size)
            .map(|(((x, y), z), w)| (x, y, z, w))
            .for_each(|(x, y, z, w)| {
                let neighbors = neighbors_4d(x, y, z, w, size);
                let neighbors = neighbors.iter().filter(|(nx, ny, nz, nw)| {
                    old_data[*nw][*nz][*ny][*nx]
                }).count();
                self.data[w][z][y][x] = if old_data[w][z][y][x] {
                    neighbors == 2 || neighbors == 3
                } else {
                    neighbors == 3
                };
            });
    }
}

fn neighbors_4d(x: usize, y: usize, z: usize, w: usize, size: usize) -> Vec<(usize, usize, usize, usize)> {
    (-1..=1).cartesian_product(-1..=1).cartesian_product(-1..=1).cartesian_product(-1..=1)
        .map(|(((x, y), z), w)| (x, y, z, w))
        .filter(|(x, y, z, w)| *x != 0 || *y != 0 || *z != 0 || *w != 0)
        .map(|(nx, ny, nz, nw)| (nx + (x as isize), ny + (y as isize), nz + (z as isize), nw + (w as isize)))
        .filter(|&(nx, ny, nz, nw)| nx >= 0 && ny >= 0 && nz >= 0 && nw >= 0)
        .map(|(nx, ny, nz, nw)| (nx as usize, ny as usize, nz as usize, nw as usize))
        .filter(|&(nx, ny, nz, nw)| nx < size && ny < size && nz < size && nw < size)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{p1, p2};

    const INPUT: &str = r#".#.
..#
###"#;

    #[test]
    fn part_1() {
        assert_eq!(112, p1(INPUT));
    }

    #[test]
    fn part_2() {
        assert_eq!(848, p2(INPUT));
    }
}