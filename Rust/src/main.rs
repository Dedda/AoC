mod year2015;
mod year2020;
mod year2025;
mod year2026;
mod util;

fn main() {
    run_year(&year2015::YEAR);
    run_year(&year2020::YEAR);
    run_year(&year2025::YEAR);
    run_year(&year2026::YEAR);
}

fn run_year(year: &Year) {
    println!("=== YEAR {} ===", year.number);
    year.days.iter().enumerate().for_each(|(day, Day(part1, part2))| {
        println!("Day {:>2}: Part 1: {:<15}  Part 2: {}", day + 1, part1(), part2());
    })
}

pub struct Year<'a> {
    pub number: u32,
    pub days: &'a[Day],
}

pub struct Day(pub fn() -> String, pub fn() -> String);
