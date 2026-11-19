use std::collections::HashMap;
use std::str::FromStr;
use itertools::Itertools;
use lazy_static::lazy_static;

static INPUT: &str = include_str!("../../../input/2015/09.txt");

lazy_static! {
    static ref LOCATIONS: Vec<String> = {
        let connections = INPUT.lines()
        .map(Connection::from_str)
        .map(Result::unwrap)
        .into_group_map_by(|c| c.from.clone());
        let mut locations: Vec<String> = connections.values().flatten().flat_map(|c| vec![c.from.clone(), c.to.clone()]).collect();
        locations.sort();
        locations.dedup();
        locations
    };
    static ref CONNECTIONS: HashMap<String, Vec<Connection>> = {
        let connections = INPUT.lines()
            .map(Connection::from_str)
            .map(Result::unwrap)
            .collect::<Vec<_>>();
        let mut all: Vec<_> = connections.iter().flat_map(|connection| vec![
            Connection {
                from: connection.to.clone(), to: connection.from.clone(),distance: connection.distance,},
            connection.clone()
        ]).collect();
        all.sort();
        all.dedup();
        all.into_iter().into_group_map_by(|c| c.from.clone())
    };
}

pub fn part_1() -> String {
    CONNECTIONS.keys().map(|k| {
        let visited = vec![k.clone()];
        find_shortest(k, visited, 0)
    }).min().unwrap().to_string()
}

pub fn part_2() -> String {
    CONNECTIONS.keys().map(|k| {
        let visited = vec![k.clone()];
        find_longest(k, visited, 0)
    }).max().unwrap().to_string()
}

fn find_shortest(from: &str, visited: Vec<String>, distance: usize) -> usize {
    if LOCATIONS.iter().all(|l| visited.contains(l)) {
        return distance;
    }
    CONNECTIONS.get(from).unwrap().iter().filter(|next| !visited.contains(&next.to)).map(|c| {
        let mut visited = visited.clone();
        visited.push(c.to.clone());
        find_shortest(&c.to, visited, distance + c.distance)
    }).min().unwrap()
}

fn find_longest(from: &str, visited: Vec<String>, distance: usize) -> usize {
    if LOCATIONS.iter().all(|l| visited.contains(l)) {
        return distance;
    }
    CONNECTIONS.get(from).unwrap().iter().filter(|next| !visited.contains(&next.to)).map(|c| {
        let mut visited = visited.clone();
        visited.push(c.to.clone());
        find_longest(&c.to, visited, distance + c.distance)
    }).max().unwrap()
}

#[derive(Debug, Clone, Ord, PartialOrd, PartialEq, Eq)]
struct Connection {
    from: String,
    to: String,
    distance: usize,
}

impl FromStr for Connection {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts = s.split(" = ").collect::<Vec<_>>();
        let distance = parts[1].parse().unwrap();
        let parts = parts[0].split(" to ").collect::<Vec<_>>();
        let from = parts[0];
        let to = parts[1];
        Ok(Self {
            from: from.to_string(),
            to: to.to_string(),
            distance,
        })
    }
}