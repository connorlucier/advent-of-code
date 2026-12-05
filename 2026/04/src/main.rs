use std::{
    fs::File,
    io::{BufRead, BufReader},
};

fn main() {
    let input = parse_input();
    println!("{}", part1(&input));
    println!("{}", part2(&input));
}

fn parse_input() -> Vec<String> {
    let file = File::open("input.txt").expect("Could not open file");
    let reader = BufReader::new(file);

    reader
        .lines()
        .map(|l| l.expect("Failed to parse line"))
        .collect()
}

fn part1(input: &[String]) -> usize {
    input.iter().map(|l| shortest_pattern(l).len()).sum()
}

fn part2(input: &[String]) -> usize {
    shortest_pattern(&input.join("")).len()
}

fn shortest_pattern(value: &str) -> &str {
    for n in 1..value.len() {
        let max_mul = if value.len() % n == 0 {
            value.len() / n
        } else {
            value.len() / n + 1
        };

        let grp: Vec<&str> = (0..max_mul)
            .map(|m| &value[n * m..(n * (m + 1)).min(value.len())])
            .collect();

        if is_valid(&grp) {
            return &value[0..n];
        }
    }
    value
}

fn is_valid(grp: &[&str]) -> bool {
    let first = grp.first().expect("Must test at least one string");
    let mut pattern: Vec<char> = first.chars().collect();
    for i in 0..first.len() {
        for v in grp
            .iter()
            .map(|&v| v.chars().collect::<Vec<char>>())
            .skip(1)
        {
            if i >= v.len() || v[i] == '?' {
                continue;
            }
            if pattern[i] == '?' {
                pattern[i] = v[i];
            }
            if pattern[i] != v[i] {
                return false;
            }
        }
    }

    true
}
