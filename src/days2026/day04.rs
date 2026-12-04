// Advent of Code day 4
// https://adventofcode.com/2026/day/4

use std::vec;

pub fn part1(input: &str) -> u64 {
    let mut total: u64 = 0;

    // iterate over barcodes
    for line in input.lines() {
        let barcode: Vec<char> = line.chars().collect();
        
        // try every possible sequence length
        for length in 1..=barcode.len() {
            let mut sequence = vec!['?'; length];
            let mut valid = true;

            // iter over barcode colors
            for (index, &color) in barcode.iter().enumerate() {
                
                // if the color is ? just skipi t
                if color == '?' {
                    continue;

                }

                let position = index % length;

                // assign color to an empty pos
                if sequence[position] == '?' {
                    sequence[position] = color;
                }
                // check for color conflict
                else if sequence[position] != color {
                    valid = false;
                    break;
                }
            }

            if valid {
                total += length as u64;
                break;
            }
        }
    }
    return total;
}

pub fn part2(input: &str) -> u64 {
    todo!()
}