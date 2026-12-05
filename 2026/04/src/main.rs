use std::fs;

fn main() {
    let input = parse_input();
    println!("{}", part1(&input));
    println!("{}", part2(&input));
}

fn parse_input() -> Vec<Vec<u8>> {
    fs::read_to_string("input.txt")
        .expect("Failed to parse file")
        .lines()
        .map(Vec::from)
        .collect()
}

fn part1(input: &[Vec<u8>]) -> usize {
    input.iter().map(|l| shortest_pattern(l)).sum()
}

fn part2(input: &[Vec<u8>]) -> usize {
    shortest_pattern(&input.concat())
}

fn shortest_pattern(value: &[u8]) -> usize {
    (1..value.len())
        .find(|&n| is_pattern(value, n))
        .unwrap_or(value.len())
}

fn is_pattern(value: &[u8], n: usize) -> bool {
    let mut pattern = value[..n].to_vec();
    value[n..].chunks(n).all(|v| {
        for i in 0..pattern.len().min(v.len()) {
            if pattern[i] == b'?' {
                pattern[i] = v[i];
            }
            if v[i] != b'?' && pattern[i] != v[i] {
                return false;
            }
        }
        true
    })
}
