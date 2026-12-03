pub fn read_2d_char_vec(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|line| line.chars().collect::<Vec<_>>()).collect::<Vec<_>>()
}