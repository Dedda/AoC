
fn main() {
}

pub struct Year<'a> {
    pub days: &'a[Day],
}

pub struct Day(pub fn() -> String, pub fn() -> String);
