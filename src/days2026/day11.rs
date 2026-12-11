// Advent of Code: Day 11, 2026
// https://adventofcode.com/2026/day/11

// Solution by: Michal Švrček

// Algorithms used: Instruction Interpretation, Backward Interval Propagation

type Interval = (i128, i128);

enum Operation {
    Add(i64),
    Subtract(i64),
}

enum Condition {
    Always,
    LessThan(i64),
    GreaterThan(i64),
}

struct Instruction {
    operation: Operation,
    condition: Condition,
}

fn parse_instruction(line: &str) -> Instruction {
    let (operation, condition) = match line.split_once(" if ") {
        Some((operation, condition)) => (operation, condition),
        None => (line, ""),
    };

    // parse operation
    let operation = if let Some(value) =
        operation.strip_prefix("acc = acc + ")
    {
        Operation::Add(value.parse().unwrap())
    } else {
        let value = operation
            .strip_prefix("acc = ")
            .unwrap()
            .strip_suffix(" - acc")
            .unwrap();

        Operation::Subtract(value.parse().unwrap())
    };

    // parse condition
    let condition = if let Some(value) =
        condition.strip_prefix("acc < ")
    {
        Condition::LessThan(value.parse().unwrap())
    } else if let Some(value) =
        condition.strip_prefix("acc > ")
    {
        Condition::GreaterThan(value.parse().unwrap())
    } else {
        Condition::Always
    };

    Instruction {
        operation,
        condition,
    }
}

fn parse_program(input: &str) -> Vec<Instruction> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(parse_instruction)
        .collect()
}

fn execute(program: &[Instruction], mut acc: i64) -> i64 {
    for instruction in program {
        // evaluate condition
        let allowed = match instruction.condition {
            Condition::Always => true,
            Condition::LessThan(value) => acc < value,
            Condition::GreaterThan(value) => acc > value,
        };

        if !allowed {
            continue;
        }

        // execute operation
        acc = match instruction.operation {
            Operation::Add(value) => acc + value,
            Operation::Subtract(value) => value - acc,
        };
    }

    acc
}

fn merge_intervals(mut intervals: Vec<Interval>) -> Vec<Interval> {
    intervals.sort_unstable();

    let mut merged: Vec<Interval> = Vec::new();

    // merge overlapping and adjacent intervals
    for (start, end) in intervals {
        if let Some(last) = merged.last_mut() {
            if start <= last.1.saturating_add(1) {
                last.1 = last.1.max(end);
                continue;
            }
        }

        merged.push((start, end));
    }

    merged
}

fn reverse_interval(
    operation: &Operation,
    interval: Interval,
) -> Interval {
    let (start, end) = interval;

    // reverse arithmetic operation
    match operation {
        Operation::Add(value) => {
            let value = *value as i128;

            (start - value, end - value)
        }

        Operation::Subtract(value) => {
            let value = *value as i128;

            (value - end, value - start)
        }
    }
}

fn restrict_interval(
    interval: Interval,
    condition: &Condition,
    executed: bool,
) -> Option<Interval> {
    let (mut start, mut end) = interval;

    // restrict interval according to instruction condition
    match condition {
        Condition::Always => {
            if !executed {
                return None;
            }
        }

        Condition::LessThan(value) => {
            let value = *value as i128;

            if executed {
                end = end.min(value - 1);
            } else {
                start = start.max(value);
            }
        }

        Condition::GreaterThan(value) => {
            let value = *value as i128;

            if executed {
                start = start.max(value + 1);
            } else {
                end = end.min(value);
            }
        }
    }

    // discard invalid intervals
    if start <= end {
        Some((start, end))
    } else {
        None
    }
}

fn reverse_execute(
    program: &[Instruction],
    target: i64,
) -> Vec<Interval> {
    let target = target as i128;

    let mut intervals = vec![(target, target)];

    // process instructions in reverse order
    for instruction in program.iter().rev() {
        let mut previous = Vec::new();

        for &interval in &intervals {
            // case 1: instruction was executed
            let candidate = reverse_interval(
                &instruction.operation,
                interval,
            );

            if let Some(valid) = restrict_interval(
                candidate,
                &instruction.condition,
                true,
            ) {
                previous.push(valid);
            }

            // case 2: instruction was skipped
            if let Some(valid) = restrict_interval(
                interval,
                &instruction.condition,
                false,
            ) {
                previous.push(valid);
            }
        }

        // merge intervals to reduce state space
        intervals = merge_intervals(previous);

        // stop if no valid locations remain
        if intervals.is_empty() {
            break;
        }
    }

    intervals
}

pub fn part1(input: &str) -> i64 {
    let program = parse_program(input);

    execute(&program, 2026)
}

pub fn part2(input: &str) -> u128 {
    let program = parse_program(input);
    let intervals = reverse_execute(&program, 2026);

    // count all valid location IDs
    intervals
        .iter()
        .map(|&(start, end)| (end - start + 1) as u128)
        .sum()
}