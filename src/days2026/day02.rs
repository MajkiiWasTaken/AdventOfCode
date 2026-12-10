// Advent of code: day 2, 2026
// https://adventofcode.com/2026/day/2

// Solution by: Michal Švrček

// Part 1: Modular Arithmetic
// Part 2: Greedy Algorithm

pub fn part1(input: &str) -> u64 {
    let colors = ['r', 'o', 'y', 'g', 'b', 'v'];

    let mut current: u64 = 0;
    let mut distance: u64 = 0;

    for instruction in input.trim().chars() {
        let target = colors.iter().position(|&color| color == instruction).unwrap() as u64;        
        println!("Color: {} | Index: {}", instruction, target);

        let mut pass: u64 = (target + 6 - current) % 6;
        if pass == 0 {
            pass = 6;
        }

        distance += pass;
        current = target;
    }

    return distance;
}

pub fn part2(input: &str) -> u64 {
    let colors = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut counts = [0u64; 6];

    let mut current: usize = 0;
    let mut distance: u64 = 0;

    // count occurrences of each color
    for instruction in input.trim().chars() {
        let target = colors
            .iter()
            .position(|&color| color == instruction)
            .unwrap();

        counts[target] += 1;
    }

    // greedy algorithm
    while counts.iter().any(|&count| count > 0) {
        let mut best_target: usize = 0;
        let mut best_distance: u64 = 0;

        for target in 0..colors.len() {
            if counts[target] == 0 {
                continue;
            }

            let mut pass = ((target + 6 - current) % 6) as u64;

            if pass == 0 {
                pass = 6;
            }

            if pass > best_distance {
                best_distance = pass;
                best_target = target;
            }
        }

        counts[best_target] -= 1;
        distance += best_distance;
        current = best_target;
    }

    distance
}