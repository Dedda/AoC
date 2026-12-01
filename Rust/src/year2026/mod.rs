mod day01;

use crate::{Day, Year};

pub static YEAR: Year = Year{
    number: 2026,
    days: &[
        Day(day01::part_1, day01::part_2),
    ],
};