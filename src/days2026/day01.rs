// Advent of code day 1
// https://adventofcode.com/2026/day/1

use std::{collections::HashMap, mem::take, vec};

pub fn part1(input: &str) -> u64 {
    let mut counts: HashMap<u64, u64> = HashMap::new();
    
    // add all numbers into hashmap
    for line in input.lines() {
        let id: u64 = line.trim().parse().unwrap();
        
        *counts.entry(id).or_insert(0) += 1;
    }

    // sort by id occurence desc 
    let mut sorted: Vec<(u64, u64)> = counts.into_iter().collect();

    sorted.sort_by(|a,b| b.1.cmp(&a.1));

    // test print
    for (id, count) in sorted.iter().take(3) {
        println!("ID: {} | Cnt: {}", id, count);
    }

    // return product of the three numbers as result
    let result = sorted.iter().take(3).map(|(id, _)| *id).product();

    return result;
}

pub fn part2(input: &str) -> u64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = include_str!("../../inputs/day01.txt");

        assert_eq!(part1(input), 186276);
    }
}