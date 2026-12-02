use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
};

fn main() {
    let values = read_values();
    println!("{}", part1(&values));
    println!("{}", part2(&values));
}

fn read_values() -> Vec<usize> {
    let file = File::open("input.txt").expect("Could not open file");
    let reader = BufReader::new(file);
    return reader
        .lines()
        .map(|l| l.unwrap().parse::<usize>().unwrap())
        .collect();
}

fn part1(values: &[usize]) -> usize {
    let mut counts: Vec<(usize, usize)> = values
        .iter()
        .fold(HashMap::new(), |mut map, &val| {
            *map.entry(val).or_insert(0) += 1;
            map
        })
        .into_iter()
        .map(|(v, c)| (c, v))
        .collect();

    counts.sort();
    return counts.into_iter().rev().take(3).map(|(_, v)| v).product();
}

fn part2(values: &[usize]) -> usize {
    let mut counts: Vec<(usize, usize)> = values
        .iter()
        .fold(HashMap::new(), |mut map, &val| {
            *map.entry(val).or_insert(0) += 1;
            map
        })
        .into_iter()
        .map(|(v, c)| (c, v))
        .collect();

    counts.sort();
    return counts.into_iter().take(3).map(|(_, v)| v).product();
}
