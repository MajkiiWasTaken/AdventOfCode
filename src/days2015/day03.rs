// Advent of Code: Day 3, 2015
// https://adventofcode.com/2015/day/3

// Solution by: Michal Švrček

// Algorithms used: Grid Traversal, HashSet

use std::collections::HashSet;

type Point = (i64, i64);

fn move_position(position: &mut Point, direction: char) {
    match direction {
        '^' => position.1 += 1,
        'v' => position.1 -= 1,
        '>' => position.0 += 1,
        '<' => position.0 -= 1,
        _ => unreachable!(),
    }
}

pub fn part1(input: &str) -> usize {
    let mut position: Point = (0, 0);
    let mut visited = HashSet::from([position]);

    // follow Santa's movement instructions
    for direction in input.trim().chars() {
        move_position(&mut position, direction);

        // record visited house
        visited.insert(position);
    }

    visited.len()
}

pub fn part2(input: &str) -> usize {
    let mut positions: [Point; 2] = [(0, 0), (0, 0)];
    let mut visited = HashSet::from([(0, 0)]);

    // alternate between Santa and Robo-Santa
    for (index, direction) in input.trim().chars().enumerate() {
        let position = &mut positions[index % 2];

        move_position(position, direction);

        // record visited house
        visited.insert(*position);
    }

    visited.len()
}