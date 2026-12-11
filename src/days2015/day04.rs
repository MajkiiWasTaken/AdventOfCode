// Advent of Code: Day 4, 2015
// https://adventofcode.com/2015/day/4

// Solution by: Michal Švrček

// Algorithms used: Brute Force Search, MD5 Hashing

fn mine(secret: &str, zeros: usize) -> u64 {
    for number in 1u64.. {
        let candidate = format!("{}{}", secret, number);
        let hash = md5::compute(candidate.as_bytes());

        let valid = match zeros {
            5 => hash[0] == 0
                && hash[1] == 0
                && hash[2] < 16,

            6 => hash[0] == 0
                && hash[1] == 0
                && hash[2] == 0,

            _ => unreachable!(),
        };

        if valid {
            return number;
        }
    }

    unreachable!()
}

pub fn part1(input: &str) -> u64 {
    mine(input.trim(), 5)
}

pub fn part2(input: &str) -> u64 {
    mine(input.trim(), 6)
}