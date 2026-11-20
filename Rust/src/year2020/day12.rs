static INPUT: &str = include_str!("../../../input/2020/12.txt");

pub fn part_1() -> String {
    p1(INPUT).to_string()
}

fn p1(input: &str) -> usize {
    let ship = Ship::default();
    read_commands(input)
        .fold(ship, |ship, (command, amt)| ship.command(command, amt))
        .manhattan()
}

pub fn part_2() -> String {
    p2(INPUT).to_string()
}

fn p2(input: &str) -> usize {
    let ship = ShipWithWaypoint::default();
    read_commands(input)
        .fold(ship, |ship, (command, amt)| {
            ship.command(command, amt)
        })
        .ship.manhattan()
}

fn read_commands(input: &str) -> impl Iterator<Item = (char, isize)> {
    input.lines()
        .map(|line| {
            let command = line.chars().next().unwrap();
            let amt = line[1..].parse::<isize>().unwrap();
            (command, amt)
        })
}

#[derive(Default)]
enum Direction {
    North,
    #[default]
    East,
    South,
    West,
}

impl Direction {
    fn left(&self) -> Direction {
        match self {
            Direction::North => Direction::West,
            Direction::East => Direction::North,
            Direction::South => Direction::East,
            Direction::West => Direction::South,
        }
    }

    fn right(&self) -> Direction {
        match self {
            Direction::North => Direction::East,
            Direction::East => Direction::South,
            Direction::South => Direction::West,
            Direction::West => Direction::North,
        }
    }
}

#[derive(Default)]
struct Ship {
    direction: Direction,
    x: isize,
    y: isize,
}

impl Ship {
    fn command(self, command: char, amt: isize) -> Self {
        let Self{
            mut direction,
            mut x,
            mut y,
        } = self;
        match command {
            'N' => y -= amt,
            'E' => x += amt,
            'S' => y += amt,
            'W' => x -= amt,
            'L' => {
                for _ in 0..amt/90 {
                    direction = direction.left();
                }
            },
            'R' => {
                for _ in 0..amt/90 {
                    direction = direction.right();
                }
            }
            'F' => match direction {
                Direction::North => y -= amt,
                Direction::East => x += amt,
                Direction::South => y += amt,
                Direction::West => x -= amt,
            }
            _ => {}
        }
        Self {
            direction,
            x,
            y,
        }
    }

    fn manhattan(&self) -> usize {
        (self.x.abs() + self.y.abs()) as usize
    }
}

#[derive(Default)]
struct ShipWithWaypoint {
    waypoint: Waypoint,
    ship: Ship,
}

impl ShipWithWaypoint {
    fn command(self, command: char, amt: isize) -> Self {
        let Self {
            mut waypoint,
            mut ship,
        } = self;
        match command {
            'N' => waypoint.y -= amt,
            'E' => waypoint.x += amt,
            'S' => waypoint.y += amt,
            'W' => waypoint.x -= amt,
            'L' | 'R' => {
                for _ in 0..amt/90 {
                    waypoint.rotate(&command);
                }
            },
            'F' => {
                ship.x += waypoint.x * amt;
                ship.y += waypoint.y * amt;
            }
            _ => {}
        }
        Self {
            waypoint,
            ship,
        }
    }
}

struct Waypoint {
    x: isize,
    y: isize,
}

impl Waypoint {
    fn rotate(&mut self, direction: &char) {
        match direction {
            'L' => {
                let new_x = self.y;
                self.y = -self.x;
                self.x = new_x;
            },
            'R' => {
                let new_y = self.x;
                self.x = -self.y;
                self.y = new_y;
            },
            _ => {}
        }
    }
}

impl Default for Waypoint {
    fn default() -> Self {
        Self {
            x: 10,
            y: -1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{p1, p2};

    const INPUT: &str = r#"F10
N3
F7
R90
F11"#;

    #[test]
    fn part_1() {
        assert_eq!(25, p1(INPUT));
    }

    #[test]
    fn part_2() {

        assert_eq!(286, p2(INPUT));
    }
}