use std::cmp::max;
use std::str::FromStr;

static INPUT: &str = include_str!("../../../input/2015/15.txt");
const TEASPOONS: usize = 100;

pub fn part_1() -> String {
    let ingredients = ingredients();
    max_combination(&ingredients, 0, vec![0; 5]).to_string()
}

pub fn part_2() -> String {
    let ingredients = ingredients();
    max_combination_500cal(&ingredients, 0, vec![0; 5]).to_string()
}

fn ingredients() -> Vec<Ingredient> {
    INPUT.lines().map(|l| l.parse().unwrap()).collect()
}

fn max_combination(ingredients_left: &[Ingredient], teaspoons: usize, acc: Vec<isize>) -> isize {
    if ingredients_left.is_empty() {
        return acc[..4].iter().map(|c| max(0, *c)).product();
    }
    let remaining_capacity = TEASPOONS - teaspoons;
    if ingredients_left.len() == 1 {
        let teaspoons = 0;
        let acc = ingredients_left[0].add_to(&acc, remaining_capacity);
        return max_combination(&[], teaspoons, acc);
    }
    ingredients_left.iter().map(|i| {
        let ingredients_left = ingredients_left.iter().filter(|l| l.name != i.name).cloned().collect::<Vec<_>>();
        (0..remaining_capacity).map(|a| max_combination(&ingredients_left, teaspoons + a, i.add_to(&acc, a))).max().unwrap()
    }).max().unwrap()
}

fn max_combination_500cal(ingredients_left: &[Ingredient], teaspoons: usize, acc: Vec<isize>) -> isize {
    if ingredients_left.is_empty() {
        if acc[4] != 500 {
            return 0;
        }
        return acc[..4].iter().map(|c| max(0, *c)).product();
    }
    let remaining_capacity = TEASPOONS - teaspoons;
    if ingredients_left.len() == 1 {
        let teaspoons = 0;
        let acc = ingredients_left[0].add_to(&acc, remaining_capacity);
        return max_combination_500cal(&[], teaspoons, acc);
    }
    ingredients_left.iter().map(|i| {
        let ingredients_left = ingredients_left.iter().filter(|l| l.name != i.name).cloned().collect::<Vec<_>>();
        (0..remaining_capacity).map(|a| max_combination_500cal(&ingredients_left, teaspoons + a, i.add_to(&acc, a))).max().unwrap()
    }).max().unwrap()
}

#[derive(Clone, Debug)]
struct Ingredient {
    name: String,
    capacity: isize,
    durability: isize,
    flavor: isize,
    texture: isize,
    calories: isize,
}

impl FromStr for Ingredient {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let categories = s.split(",").collect::<Vec<&str>>();
        let categories = categories.into_iter().map(|c| {
            let word = c.split(" ").last().unwrap();
            isize::from_str(word).unwrap()
        }).collect::<Vec<isize>>();
        let name = s.split(" ").next().unwrap().to_string();
        Ok(Self {
            name,
            capacity: categories[0],
            durability: categories[1],
            flavor: categories[2],
            texture: categories[3],
            calories: categories[4],
        })
    }
}

impl Ingredient {
    fn add_to(&self, acc: &[isize], amount: usize) -> Vec<isize> {
        let mut acc = acc.to_owned();
        acc[0] += self.capacity * amount as isize;
        acc[1] += self.durability * amount as isize;
        acc[2] += self.flavor * amount as isize;
        acc[3] += self.texture * amount as isize;
        acc[4] += self.calories * amount as isize;
        acc
    }
}
