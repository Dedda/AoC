static INPUT: &str = include_str!("../../../input/2015/02.txt");

pub fn part_1() -> String {
    let areas = input().iter().map(|(a, b, c)| [a*b, a*c, b*c]).collect::<Vec<_>>();
    let areas = areas.iter().map(|a| {
        let slack: usize = *a.iter().min().expect("no empty gifts");
        let area: usize = a.iter().sum();
        slack + area * 2
    }).collect::<Vec<_>>();
    areas.iter().sum::<usize>().to_string()
}

pub fn part_2() -> String {
    input().iter().map(|(a, b, c)| {
        let mut sides = [a, b, c];
        sides.sort();
        let ribbon = sides[0] * 2 + sides[1] * 2;
        let bow: usize = sides.into_iter().product();
        bow + ribbon
    }).sum::<usize>().to_string()
}

fn input() -> Vec<(usize, usize, usize)> {
    INPUT.lines()
        .map(|line| line.split('x'))
        .map(|line| line.map(|number| number.parse().unwrap()).collect::<Vec<usize>>())
        .map(|numbers| (numbers[0], numbers[1], numbers[2]))
        .collect()
}