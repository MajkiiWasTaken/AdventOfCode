use std::env;
use std::fs;
use std::time::Instant;

include!(concat!(env!("OUT_DIR"), "/solutions.rs"));

fn main() {
    let args: Vec<String> = env::args().collect();

    let year: u32 = args
        .get(1)
        .expect("Specify year")
        .parse()
        .expect("Invalid year");

    let day: u32 = args
        .get(2)
        .expect("Specify day")
        .parse()
        .expect("Invalid day");

    let part: u32 = args
        .get(3)
        .map(|value| value.parse().expect("Invalid part"))
        .unwrap_or(1);

    assert!(year >= 2015, "Invalid year");
    assert!((1..=25).contains(&day), "Invalid day");
    assert!((1..=2).contains(&part), "Invalid part");

    let input = fs::read_to_string(
        format!("inputs/{}/day{:02}.txt", year, day)
    )
    .expect("Input file not found");

    println!("Advent of Code {}", year);
    println!("Day {:02} | Part {}", day, part);
    println!();

    let start = Instant::now();

    match solve(year, day, part, &input) {
        Some(result) => {
            println!("Result: {}", result);
            println!("Elapsed: {:?}", start.elapsed());
        }
        None => {
            println!("Solution not implemented");
        }
    }
}