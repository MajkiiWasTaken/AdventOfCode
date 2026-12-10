// Advent of Code: Day 7, 2026
// https://adventofcode.com/2026/day/7

// Solution by: Michal Švrček

// Part 1: Recursive Dependency Resolution with Memoization
// Part 2: Sparse Gaussian Elimination

use std::collections::{HashMap, BTreeMap, BTreeSet};

type Point = (i64, i64);

enum Instruction {
    At(i64, i64),
    From(i64, i64, String),
    Between(String, String),
}

fn parse_point(input: &str) -> Point {
    let (x, y) = input.split_once(',').unwrap();

    (x.parse().unwrap(), y.parse().unwrap())
}

fn parse_instructions(input: &str) -> HashMap<String, Instruction> {
    let mut instructions = HashMap::new();

    for line in input.lines() {
        let (name, description) = line.split_once(" is ").unwrap();

        let instruction = if let Some(value) =
            description.strip_prefix("at ")
        {
            let (x, y) = parse_point(value);

            Instruction::At(x, y)
        } else if let Some(value) =
            description.strip_prefix("between ")
        {
            let (a, b) = value.split_once(" and ").unwrap();

            Instruction::Between(a.to_string(), b.to_string())
        } else {
            let (offset, origin) =
                description.split_once(" from ").unwrap();

            let (dx, dy) = parse_point(offset);

            Instruction::From(dx, dy, origin.to_string())
        };

        instructions.insert(name.to_string(), instruction);
    }

    instructions
}

fn resolve(name: &str, instructions: &HashMap<String, Instruction>, cache: &mut HashMap<String, Point>,) -> Point {
    // return previously calculated coordinates
    if let Some(&point) = cache.get(name) {
        return point;
    }

    // resolve location dependencies
    let point = match instructions.get(name) {
        Some(instruction) => instruction,
        None => panic!("Missing instruction for location: {}", name),
    };

    let point = match point {
        Instruction::At(x, y) => (*x, *y),

        Instruction::From(dx, dy, origin) => {
            let (x, y) = resolve(origin, instructions, cache);

            (x + dx, y + dy)
        }

        Instruction::Between(a, b) => {
            let (ax, ay) = resolve(a, instructions, cache);
            let (bx, by) = resolve(b, instructions, cache);

            ((ax + bx) / 2, (ay + by) / 2)
        }
    };

    // store calculated coordinates
    cache.insert(name.to_string(), point);

    point
}

pub fn part1(input: &str) -> String {
    let instructions = parse_instructions(input);
    let mut cache = HashMap::new();

    let (x, y) = resolve("SHOVEL", &instructions, &mut cache);

    format!("{},{}", x, y)
}

type Equation = BTreeMap<usize, i128>;

fn gcd(mut a: i128, mut b: i128) -> i128 {
    a = a.abs();
    b = b.abs();

    while b != 0 {
        let remainder = a % b;
        a = b;
        b = remainder;
    }

    a
}

fn normalize(row: &mut Equation, rhs: &mut (i128, i128)) {
    row.retain(|_, value| *value != 0);

    let mut divisor = gcd(rhs.0, rhs.1);

    for &value in row.values() {
        divisor = gcd(divisor, value);
    }

    if divisor > 1 {
        for value in row.values_mut() {
            *value /= divisor;
        }

        rhs.0 /= divisor;
        rhs.1 /= divisor;
    }
}

pub fn part2(input: &str) -> String {
    let mut names = BTreeSet::new();

    // collect all location names
    for line in input.lines() {
        let (name, description) = line.split_once(" is ").unwrap();

        names.insert(name);

        if let Some(value) = description.strip_prefix("between ") {
            let (a, b) = value.split_once(" and ").unwrap();

            names.insert(a);
            names.insert(b);
        } else if let Some((_, origin)) =
            description.split_once(" from ")
        {
            names.insert(origin);
        }
    }

    // place target variable last
    names.remove("X");

    let mut names: Vec<&str> = names.into_iter().collect();
    names.push("X");

    let indices: HashMap<&str, usize> = names
        .iter()
        .enumerate()
        .map(|(index, &name)| (name, index))
        .collect();

    let mut pivots: BTreeMap<usize, (Equation, (i128, i128))> =
        BTreeMap::new();

    // process all equations
    for line in input.lines() {
        let (name, description) = line.split_once(" is ").unwrap();

        let mut row = Equation::new();
        let mut rhs = (0i128, 0i128);

        let id = indices[name];

        // absolute coordinates
        if let Some(value) = description.strip_prefix("at ") {
            let (x, y) = parse_point(value);

            row.insert(id, 1);
            rhs = (x as i128, y as i128);
        }

        // midpoint equation
        else if let Some(value) =
            description.strip_prefix("between ")
        {
            let (a, b) = value.split_once(" and ").unwrap();

            *row.entry(id).or_default() += 2;
            *row.entry(indices[a]).or_default() -= 1;
            *row.entry(indices[b]).or_default() -= 1;
        }

        // relative coordinates
        else {
            let (offset, origin) =
                description.split_once(" from ").unwrap();

            let (dx, dy) = parse_point(offset);

            *row.entry(id).or_default() += 1;
            *row.entry(indices[origin]).or_default() -= 1;

            rhs = (dx as i128, dy as i128);
        }

        normalize(&mut row, &mut rhs);

        // Gaussian elimination
        loop {
            let Some((&pivot, &coefficient)) =
                row.first_key_value()
            else {
                assert_eq!(rhs, (0, 0), "Inconsistent equations");
                break;
            };

            if let Some((existing, existing_rhs)) =
                pivots.get(&pivot)
            {
                let factor = existing[&pivot];

                // multiply current equation
                for value in row.values_mut() {
                    *value *= factor;
                }

                // subtract existing equation
                for (&index, &value) in existing {
                    *row.entry(index).or_default() -=
                        coefficient * value;
                }

                rhs.0 =
                    rhs.0 * factor - coefficient * existing_rhs.0;

                rhs.1 =
                    rhs.1 * factor - coefficient * existing_rhs.1;

                normalize(&mut row, &mut rhs);
            } else {
                pivots.insert(pivot, (row, rhs));
                break;
            }
        }
    }

    // retrieve target coordinates
    let target = indices["X"];

    let (row, rhs) = pivots
        .get(&target)
        .expect("Target coordinates cannot be determined");

    let coefficient = row[&target];

    assert_eq!(rhs.0 % coefficient, 0);
    assert_eq!(rhs.1 % coefficient, 0);

    let x = rhs.0 / coefficient;
    let y = rhs.1 / coefficient;

    format!("{},{}", x, y)
}