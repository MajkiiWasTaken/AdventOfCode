// Advent of code: day 1, 2026
// https://adventofcode.com/2026/day/1

// Solution by: Michal Švrček

// Algorithm used: Frequency Counting and Sorting

use std::collections::HashMap;

// top 3 ids with the most occurences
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

// last 3 ids with least occurences
pub fn part2(input: &str) -> u64 {
    // !!!!!!!! SAME FUNC JUST REVERSED..... !!!!!!!!!!!!!
    let mut counts: HashMap<u64, u64> = HashMap::new();
    
    for line in input.lines() {
        let id: u64 = line.trim().parse().unwrap();
        
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut sorted: Vec<(u64, u64)> = counts.into_iter().collect();

    sorted.sort_by(|a,b| b.1.cmp(&a.1));

    for (id, count) in sorted.iter().rev().take(3) {
        println!("ID: {} | Cnt: {}", id, count);
    }

    // reverse.....
    let result = sorted.iter().rev().take(3).map(|(id, _)| *id).product();

    return result;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = include_str!("../../inputs/2026/day01.txt");

        assert_eq!(part1(input), 186276);
    }
}