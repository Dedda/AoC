use std::str::FromStr;

static INPUT: &str = include_str!("../../../input/2015/14.txt");
const RACE_TIME: usize = 2503;

pub fn part_1() -> String {
    let stats = stats();
    stats.iter().map(|s| s.distance_after(RACE_TIME)).max().unwrap().to_string()
}

pub fn part_2() -> String {
    let mut reindeers = stats().into_iter().map(Reindeer::from).collect::<Vec<_>>();
    for _ in 0..RACE_TIME {
        reindeers.iter_mut().for_each(Reindeer::tick);
        let max = reindeers.iter().map(|r| r.covered).max().unwrap();
        reindeers.iter_mut().filter(|r| r.covered == max).for_each(|r| r.points += 1);
    }
    reindeers.iter().map(|r| r.points).max().unwrap().to_string()
}

fn stats() -> Vec<ReindeerStats> {
    INPUT.lines()
        .map(ReindeerStats::from_str)
        .map(Result::unwrap)
        .collect()
}

struct ReindeerStats {
    speed: usize,
    duration: usize,
    rest: usize,
}

impl FromStr for ReindeerStats {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let words = s.split(" ").collect::<Vec<_>>();
        let speed = words[3].parse().unwrap();
        let duration = words[6].parse().unwrap();
        let rest = words[13].parse().unwrap();
        Ok(Self {
            speed,
            duration,
            rest,
        })
    }
}

impl ReindeerStats {
    fn distance_after(&self, time: usize) -> usize {
        let mut covered = 0;
        let mut elapsed = 0;
        loop {
            if elapsed >= time {
                break;
            }
            if elapsed + self.duration <= time {
                covered += self.speed * self.duration;
                elapsed += self.duration + self.rest;
            } else {
                covered += (time - elapsed) * self.speed;
                elapsed = time;
            }
        }
        covered
    }
}

struct Reindeer {
    stats: ReindeerStats,
    covered: usize,
    state: ReindeerState,
    points: usize,
}

enum ReindeerState {
    Bursting(usize),
    Resting(usize),
}

impl From<ReindeerStats> for Reindeer {
    fn from(stats: ReindeerStats) -> Self {
        Self {
            stats,
            covered: 0,
            state: ReindeerState::Bursting(0),
            points: 0,
        }
    }
}

impl Reindeer {
    fn tick(&mut self) {
        match self.state {
            ReindeerState::Bursting(burst) => {
                if burst >= self.stats.duration {
                    self.state = ReindeerState::Resting(1);
                } else {
                    self.state = ReindeerState::Bursting(burst + 1);
                    self.covered += self.stats.speed;
                }
            }
            ReindeerState::Resting(rested) => {
                if rested >= self.stats.rest {
                    self.state = ReindeerState::Bursting(1);
                    self.covered += self.stats.speed;
                } else {
                    self.state = ReindeerState::Resting(rested + 1);
                }
            }
        }
    }
}