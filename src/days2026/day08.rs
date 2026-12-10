// Advent of Code: Day 8, 2026
// https://adventofcode.com/2026/day/8

// Solution by: Michal Švrček

// Part 1: Iterative String Expansion
// Part 2: Binary Search and Reverse Index Mapping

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

fn sequence_length(seed_length: u128, step: u128) -> u128 {
    seed_length + step * (step + 1) / 2
}

fn find_step(seed_length: u128, index: u128) -> u128 {
    let mut low = 1;
    let mut high = 1;

    // find upper search boundary
    while sequence_length(seed_length, high) <= index {
        high *= 2;
    }

    // binary search for the step
    while low < high {
        let middle = low + (high - low) / 2;

        if sequence_length(seed_length, middle) > index {
            high = middle;
        } else {
            low = middle + 1;
        }
    }

    low
}

fn resolve_character(seed: &[char], mut index: u128) -> char {
    let seed_length = seed.len() as u128;

    // trace character back to the original seed
    while index >= seed_length {
        let step = find_step(seed_length, index);

        let previous_length =
            sequence_length(seed_length, step - 1);

        let offset = index - previous_length;

        // reverse mapping to original character
        index = 2 * step - 2 - offset;
    }

    seed[index as usize]
}

pub fn part2(input: &str) -> String {
    let mut lines = input.lines();

    // parse input parameters
    let seed: Vec<char> = lines
        .next()
        .unwrap()
        .strip_prefix("Seed: ")
        .unwrap()
        .chars()
        .collect();

    let start: u128 = lines
        .next()
        .unwrap()
        .strip_prefix("Password start: ")
        .unwrap()
        .parse()
        .unwrap();

    let length: u128 = lines
        .next()
        .unwrap()
        .strip_prefix("Password length: ")
        .unwrap()
        .parse()
        .unwrap();

    // apply new security protocol
    let start_index = start + 100_000_000_000_000 - 1;

    let mut password = String::new();

    // resolve individual password characters
    for offset in 0..length {
        let character =
            resolve_character(&seed, start_index + offset);

        password.push(character);
    }

    password
}