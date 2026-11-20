mod year2015;
mod year2020;

fn main() {
    println!("=== YEAR 2015 ===");
    run_year(&year2015::YEAR);
    println!("=== YEAR 2020 ===");
    run_year(&year2020::YEAR);
}

fn run_year(year: &Year) {
    year.days.iter().enumerate().for_each(|(day, Day(part1, part2))| {
        println!("Day {}:", day + 1);
        println!("Part 1: {}", part1());
        println!("Part 2: {}", part2());
    })
}

pub struct Year<'a> {
    pub days: &'a[Day],
}

pub struct Day(pub fn() -> String, pub fn() -> String);
