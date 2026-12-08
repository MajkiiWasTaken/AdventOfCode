// Advent of Code: Day 8, 2026
// https://adventofcode.com/2026/day/8

// Solution by: Michal Švrček

pub fn part1(input: &str) -> String {
    let mut lines = input.lines();

    // parse input parameters
    let seed = lines
        .next()
        .unwrap()
        .strip_prefix("Seed: ")
        .unwrap();

    let start: usize = lines
        .next()
        .unwrap()
        .strip_prefix("Password start: ")
        .unwrap()
        .parse()
        .unwrap();

    let length: usize = lines
        .next()
        .unwrap()
        .strip_prefix("Password length: ")
        .unwrap()
        .parse()
        .unwrap();

    // initialize sequence
    let mut sequence: Vec<char> = seed.chars().collect();
    let mut step = 1;

    let start_index = start - 1;
    let end_index = start_index + length;

    // extend sequence until password is available
    while sequence.len() < end_index {
        let from = step - 1;
        let to = from + step;

        // copy and reverse selected characters
        let reversed: Vec<char> = sequence[from..to]
            .iter()
            .rev()
            .copied()
            .collect();

        sequence.extend(reversed);

        step += 1;
    }

    // extract password
    sequence[start_index..end_index]
        .iter()
        .collect()
}

pub fn part2(input: &str) -> u64 {
    todo!()
}