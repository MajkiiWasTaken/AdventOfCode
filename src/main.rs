mod days2026;

use std::env;
use std::fs;

fn main() {
    let day: u32 = env::args()
        .nth(1)
        .expect("Specify day")
        .parse()
        .expect("Invalid day");

    let part: u32 = env::args()
        .nth(2)
        .unwrap_or_else(|| "1".to_string())
        .parse()
        .expect("Invalid part");

    let input = fs::read_to_string(
        format!("inputs/day{:02}.txt", day)
    )
    .expect("Input file not found");

    println!("Advent of Code 2026");
    println!("Day {:02} | Part {}", day, part);

    let result = match (day, part) {
        (1, 1) => days2026::day01::part1(&input),
        // (1, 2) => days2026::day01::part2(&input),
        // (2, 1) => days2026::day02::part1(&input),
        // (2, 2) => days2026::day02::part2(&input),

        _ => {
            println!("Solution not implemented");
            return;
        }
    };

    println!("Result: {}", result);
}