mod day01;
mod day02;

use crate::{Day, Year};

pub static YEAR: Year = Year{
    number: 2026,
    days: &[
        Day(day01::part_1, day01::part_2),
        Day(day02::part_1, day02::part_2)
    ],
};