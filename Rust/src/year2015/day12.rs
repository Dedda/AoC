use serde_json::Value;

static INPUT: &str = include_str!("../../../input/2015/12.txt");

pub fn part_1() -> String {
    let v: Value = serde_json::from_str(INPUT).unwrap();
    add_numbers_1(&v).to_string()
}

pub fn part_2() -> String {
    let v: Value = serde_json::from_str(INPUT).unwrap();
    add_numbers_2(&v).to_string()
}

fn add_numbers_1(v: &Value) -> isize {
    match v {
        Value::Null => 0,
        Value::Bool(_) => 0,
        Value::Number(n) => n.as_i64().unwrap() as isize,
        Value::String(_) => 0,
        Value::Array(arr) => arr.iter().map(add_numbers_1).sum(),
        Value::Object(obj) => obj.values().map(add_numbers_1).sum(),
    }
}

fn add_numbers_2(v: &Value) -> isize {
    let red = Value::String("red".to_string());
    match v {
        Value::Null => 0,
        Value::Bool(_) => 0,
        Value::Number(n) => n.as_i64().unwrap() as isize,
        Value::String(_) => 0,
        Value::Array(arr) => arr.iter().map(add_numbers_2).sum(),
        Value::Object(obj) => {
            if obj.values().any(|v| { v.eq(&red) }) {
                return 0;
            }
            obj.values().map(add_numbers_2).sum()
        },
    }
}