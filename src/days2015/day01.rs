// Advent of Code: day 1, 2015
// https://adventofcode.com/2015/day/1

// Solution by: Michal Švrček

pub fn part1(input: &str) -> i64 {
    let mut total = 0;

    for instruction in input.trim().chars() {
        if instruction == '(' {
            total += 1
        }
        else {
            total -= 1
        }
    }

    return total;
}

pub fn part2(input: &str) -> i64 {
    let mut total = 0;
    let mut position = 0;

    for instruction in input.trim().chars() {
        if instruction == '(' {
            total += 1
            
        }
        else {
            total -= 1
        }

        position += 1;

        if total == -1 {
            break;
        }
        
    }

    return position;
}