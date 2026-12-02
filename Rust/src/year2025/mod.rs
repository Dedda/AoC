use crate::{Day, Year};

pub mod day01;
pub mod day02;
pub mod day03;
pub mod day04;
pub mod day05;
pub mod day06;
pub mod day07;

pub static YEAR: Year = Year{
    number: 2025,
    days: &[
        Day(day01::part_1, day01::part_2),
        Day(day02::part_1, day02::part_2),
        Day(day03::part_1, day03::part_2),
        Day(day04::part_1, day04::part_2),
        Day(day05::part_1, day05::part_2),
        Day(day06::part_1, day06::part_2),
        Day(day07::part_1, day07::part_2),
    ],
};