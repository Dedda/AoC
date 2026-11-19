mod year2015;

fn main() {
    (0..16).for_each(|day| {
        let Day(part1, part2) = year2015::YEAR.days[day];
        println!("Day {}:", day + 1);
        println!("Part 1: {}", part1());
        println!("Part 2: {}", part2());
    })
}

pub struct Year<'a> {
    pub days: &'a[Day],
}

pub struct Day(pub fn() -> String, pub fn() -> String);
