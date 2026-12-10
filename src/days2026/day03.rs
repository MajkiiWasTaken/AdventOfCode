// Advent of code: day 3, 2026
// https://adventofcode.com/2026/day/3

// Solution by: Michal Švrček

// Part 1: Brute Force Square Detection
// Part 2: Computational Geometry and Vector Rotation

use std::collections::HashSet;

pub fn part1(input: &str) -> u64 {
    // new grid
    let grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();

    let height = grid.len(); 
    let width = grid[0].len();
    let mut count = 0;

    for y in 0..height {
        for x in 0..width {
            if grid[y][x] != '#' {
                continue;
            }
            
            for next_x in (x + 1)..width {
                if grid[y][next_x] != '#' {
                    continue;
                }

                // found left corner
                let side = next_x - x;
                let bottom_y = y + side;

                // if y overflows height break
                if bottom_y >= height {
                    break;
                }

                // found bottom points of the corner
                if grid[bottom_y][x] == '#' && grid[bottom_y][next_x] == '#'{
                    count += 1;
                }
            }
        }
    }

    return count;
}

pub fn part2(input: &str) -> u64 {
    let mut trees: HashSet<(i64, i64)> = HashSet::new();
    let mut count: u64 = 0;

    // store tree coords
    for (y, line) in input.lines().enumerate() {
        for (x, character) in line.chars().enumerate() {
            if character == '#' {
                trees.insert((x as i64, y as i64));
            }
        }
    }

    // iterate over pairs
    for &(ax, ay) in &trees {
        for &(bx, by) in &trees {
            if ax == bx && ay == by {
                continue;
            }

            // calculate vector AB
            let dx = bx - ax;
            let dy = by - ay;

            // calculate corner C
            let cx = bx - dy;
            let cy = by + dx;

            // calculate corner D
            let corner_dx = ax - dy;
            let corner_dy = ay + dx;

            // check if remaining corners exist..
            if trees.contains(&(cx, cy))
                && trees.contains(&(corner_dx, corner_dy))
            {
                count += 1;
            }
        }
    }

    // each square counted 4 times so divide....
    return count / 4;
}