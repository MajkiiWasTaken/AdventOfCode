// Advent of code day 2
// https://adventofcode.com/2026/day/2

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
    todo!()
}