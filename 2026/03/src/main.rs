use std::{
    fs::File,
    io::{BufRead, BufReader},
    ops::Range,
};

fn main() {
    let input = parse_input();
    println!("{}", part1(&input));
    println!("{}", part2(&input));
}

fn parse_input() -> Vec<Vec<bool>> {
    let file = File::open("input.txt").expect("Could not open file");
    let reader = BufReader::new(file);

    let mut result: Vec<Vec<bool>> = Vec::new();
    for l in reader.lines() {
        result.push(
            l.expect("Failed to read line")
                .chars()
                .map(|c| c == '#')
                .collect(),
        );
    }

    result
}

fn get_widths(input: &Vec<Vec<bool>>) -> Range<usize> {
    return 1..input.first().expect("No first row").len();
}

fn test(input: &Vec<Vec<bool>>, r: usize, c: usize, x: usize, y: usize) -> bool {
    let width = input.first().expect("No first row").len();
    let height = input.len();
    r + x + y < height
        && c + x < width
        && c.checked_sub(y).is_some()
        && input[r][c]
        && input[r + y][c + x]
        && input[r + x + y][c + x - y]
        && input[r + x][c - y]
}

fn part1(input: &Vec<Vec<bool>>) -> usize {
    let mut result = 0;
    for w in get_widths(input) {
        for (r, row) in input.iter().enumerate() {
            for (c, _) in row.iter().enumerate() {
                result += if test(&input, r, c, w, 0) { 1 } else { 0 };
            }
        }
    }
    result
}

fn part2(input: &Vec<Vec<bool>>) -> usize {
    let mut result = 0;
    for w in get_widths(input) {
        let test_cases: Vec<(usize, usize)> = (1..=w).map(|i| (i, w - i)).collect();
        for (r, row) in input.iter().enumerate() {
            for (c, _) in row.iter().enumerate() {
                for (x, y) in test_cases.iter() {
                    result += if test(&input, r, c, *x, *y) { 1 } else { 0 };
                }
            }
        }
    }

    result
}
