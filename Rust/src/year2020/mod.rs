mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;
mod day07;
mod day08;
mod day09;
mod day10;
mod day11;
mod day12;
mod day13;
mod day14;
mod day15;
mod day16;
mod day17;

use crate::{Day, Year};

pub static YEAR: Year = Year {
    number: 2020,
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
        Day(day17::part_1, day17::part_2),
    ],
};