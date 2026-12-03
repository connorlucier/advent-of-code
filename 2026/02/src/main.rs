use std::collections::HashMap;
use std::fs;

fn main() {
    let input = parse_input();
    println!("{}", part1(&input));
    println!("{}", part2(&input));
}

fn parse_input() -> String {
    fs::read_to_string("input.txt")
        .expect("Could not open file")
        .trim()
        .to_owned()
}

fn part1(input: &str) -> i32 {
    let mut dist = 0;
    let mut prev = 'r';
    for cur in input.chars() {
        let (pos1, pos2) = (
            pos(prev).expect("Invalid input"),
            pos(cur).expect("Invalid input"),
        );

        dist += if pos2 - pos1 > 0 {
            pos2 - pos1
        } else {
            pos2 - pos1 + 6
        };

        prev = cur;
    }

    dist
}

fn part2(input: &str) -> i32 {
    let counts: HashMap<char, usize> = input.chars().fold(HashMap::new(), |mut map, val| {
        *map.entry(val).or_insert(0) += 1;
        map
    });

    // this order maximizes distance
    // r -> r = 6, r -> v = 5, v -> b = 5, etc.
    let new_input = ['r', 'v', 'b', 'g', 'y', 'o']
        .map(|c| c.to_string().repeat(counts.get(&c).copied().unwrap_or(0)))
        .join("");

    part1(&new_input)
}

const fn pos(b: char) -> Option<i32> {
    match b {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    }
}
