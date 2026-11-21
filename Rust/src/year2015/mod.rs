use crate::{Day, Year};

pub mod day01;
pub mod day02;
pub mod day03;
pub mod day04;
pub mod day05;
pub mod day06;
pub mod day07;
pub mod day08;
pub mod day09;
pub mod day10;
pub mod day11;
pub mod day12;
pub mod day13;
pub mod day14;
pub mod day15;
pub mod day16;

pub static YEAR: Year = Year{
    number: 2015,
    days: &[
        Day(day01::part_1, day01::part_2),
        Day(day02::part_1, day02::part_2),
        Day(day03::part_1, day03::part_2),
        Day(day04::part_1, day04::part_2),
        Day(day05::part_1, day05::part_2),
        Day(day06::part_1, day06::part_2),
        Day(day07::part_1, day07::part_2),
        Day(day08::part_1, day08::part_2),
        Day(day09::part_1, day09::part_2),
        Day(day10::part_1, day10::part_2),
        Day(day11::part_1, day11::part_2),
        Day(day12::part_1, day12::part_2),
        Day(day13::part_1, day13::part_2),
        Day(day14::part_1, day14::part_2),
        Day(day15::part_1, day15::part_2),
        Day(day16::part_1, day16::part_2),
    ],
};