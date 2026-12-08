// Advent of code: day 5, 2026
// https://adventofcode.com/2026/day/5

// Solution by: Michal Švrček

// Advent of Code: Day 5, 2026
// https://adventofcode.com/2026/day/5

// Solution by: Michal Švrček

use std::collections::HashSet;

enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(String, String),
    Octal,
    Backspace,
}

fn parse_button(input: &str) -> Button {
    let button = input
        .trim_start_matches('[')
        .trim_end_matches(']');

    match button {
        "oct" => Button::Octal,
        "bksp" => Button::Backspace,

        _ => {
            if let Some(number) = button.strip_prefix('*') {
                Button::Multiply(number.parse().unwrap())
            } else if let Some(number) = button.strip_prefix('/') {
                Button::Divide(number.parse().unwrap())
            } else if let Some((from, to)) = button.split_once("->") {
                Button::Replace(from.to_string(), to.to_string())
            } else {
                Button::Append(button.parse().unwrap())
            }
        }
    }
}

fn apply_button(value: u64, button: &Button) -> u64 {
    match button {
        Button::Append(number) => {
            format!("{}{}", value, number).parse().unwrap()
        }

        Button::Multiply(number) => value * number,

        Button::Divide(number) => value / number,

        Button::Replace(from, to) => {
            value
                .to_string()
                .replace(from.as_str(), to.as_str())
                .parse()
                .unwrap()
        }

        Button::Octal => {
            format!("{:o}", value).parse().unwrap()
        }

        Button::Backspace => value / 10,
    }
}

pub fn part1(input: &str) -> u64 {
    // parse available buttons
    let buttons: Vec<Button> = input
        .split_whitespace()
        .map(parse_button)
        .collect();

    // initialize reachable values
    let mut visited = HashSet::from([0u64]);
    let mut current = HashSet::from([0u64]);

    // maximum of three button presses
    for _ in 0..3 {
        let mut next = HashSet::new();

        for &value in &current {
            for button in &buttons {
                let result = apply_button(value, button);

                // store only newly discovered values
                if visited.insert(result) {
                    next.insert(result);
                }
            }
        }

        current = next;
    }

    // sum all distinct reachable values
    visited.iter().sum()
}

pub fn part2(input: &str) -> u64 {
    // parse available buttons
    let buttons: Vec<Button> = input
        .split_whitespace()
        .map(parse_button)
        .collect();

    // initialize reachable values
    let mut visited = HashSet::from([0u64]);
    let mut current = HashSet::from([0u64]);

    // continue until no new values are found
    while !current.is_empty() {
        let mut next = HashSet::new();

        for &value in &current {
            for button in &buttons {
                let result = apply_button(value, button);

                // display supports only four digits
                if result > 9999 {
                    continue;
                }

                // store only newly discovered values
                if visited.insert(result) {
                    next.insert(result);
                }
            }
        }

        current = next;
    }

    // sum all distinct reachable values
    visited.iter().sum()
}