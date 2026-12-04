use std::{
    fs::File,
    io::{BufRead, BufReader},
};

fn main() {
    let input = parse_input();
    println!("{}", part1(&input));
    println!("{}", part2(&input));
}

fn parse_input() -> Vec<Vec<bool>> {
    let file = File::open("input.txt").expect("Could not open file");
    let reader = BufReader::new(file);

    reader
        .lines()
        .map(|l| {
            l.expect("Failed to read line")
                .chars()
                .map(|c| c == '#')
                .collect()
        })
        .collect()
}

fn count_squares(input: &[Vec<bool>], rotate: bool) -> usize {
    let width = input.first().expect("No first row").len();
    let height = input.len();
    let test = |r: usize, c: usize, x: usize, y: usize| {
        r + x + y < height
            && c + x < width
            && y <= c
            && input[r + y][c + x]
            && input[r + x + y][c + x - y]
            && input[r + x][c - y]
    };

    let mut result = 0;
    for w in 1..width {
        let max_y = if rotate { w - 1 } else { 0 };
        for (r, row) in input.iter().enumerate() {
            for (c, &is_tree) in row.iter().enumerate() {
                if is_tree {
                    for y in 0..=max_y {
                        result += usize::from(test(r, c, w - y, y));
                    }
                }
            }
        }
    }

    result
}

fn part1(input: &[Vec<bool>]) -> usize {
    count_squares(input, false)
}

fn part2(input: &[Vec<bool>]) -> usize {
    count_squares(input, true)
}
