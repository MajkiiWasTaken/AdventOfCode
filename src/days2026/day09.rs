// Advent of Code: Day 9, 2026
// https://adventofcode.com/2026/day/9

// Solution by: Michal Švrček

// Advent of Code: Day 9, 2026
// https://adventofcode.com/2026/day/9

// Solution by: Michal Švrček

const UP: u8 = 1;
const RIGHT: u8 = 2;
const DOWN: u8 = 4;
const LEFT: u8 = 8;

const SHAPES: [u8; 6] = [
    UP | DOWN,
    LEFT | RIGHT,
    RIGHT | DOWN,
    LEFT | DOWN,
    UP | RIGHT,
    UP | LEFT,
];

const DIRECTIONS: [(isize, isize, u8, u8); 4] = [
    (0, -1, UP, DOWN),
    (1, 0, RIGHT, LEFT),
    (0, 1, DOWN, UP),
    (-1, 0, LEFT, RIGHT),
];

type Grid = Vec<Vec<Vec<u8>>>;

fn parse_grid(input: &str) -> Grid {
    input
        .lines()
        .map(|line| {
            line.chars()
                .map(|tile| match tile {
                    '.' => SHAPES.to_vec(),
                    '#' => vec![0],
                    '|' => vec![UP | DOWN],
                    '-' => vec![LEFT | RIGHT],
                    'F' => vec![RIGHT | DOWN],
                    '7' => vec![LEFT | DOWN],
                    'L' => vec![UP | RIGHT],
                    'J' => vec![UP | LEFT],
                    _ => panic!("Unknown tile: {}", tile),
                })
                .collect()
        })
        .collect()
}

fn is_valid(grid: &Grid, x: usize, y: usize, shape: u8) -> bool {
    let height = grid.len() as isize;
    let width = grid[0].len() as isize;

    for (dx, dy, direction, opposite) in DIRECTIONS {
        let nx = x as isize + dx;
        let ny = y as isize + dy;

        let connected = shape & direction != 0;

        // prevent connections outside the board
        if nx < 0 || ny < 0 || nx >= width || ny >= height {
            if connected {
                return false;
            }

            continue;
        }

        // check compatibility with neighboring tile
        let compatible = grid[ny as usize][nx as usize]
            .iter()
            .any(|&neighbor| {
                connected == (neighbor & opposite != 0)
            });

        if !compatible {
            return false;
        }
    }

    true
}

fn repair_grid(grid: &mut Grid) -> bool {
    loop {
        let mut changed = false;

        for y in 0..grid.len() {
            for x in 0..grid[y].len() {
                let possibilities: Vec<u8> = grid[y][x]
                    .iter()
                    .copied()
                    .filter(|&shape| is_valid(grid, x, y, shape))
                    .collect();

                // invalid combination
                if possibilities.is_empty() {
                    return false;
                }

                if possibilities.len() != grid[y][x].len() {
                    grid[y][x] = possibilities;
                    changed = true;
                }
            }
        }

        if !changed {
            return true;
        }
    }
}

fn print_time(shape: u8) -> u64 {
    match shape {
        5 => 2,   // |
        10 => 3,  // -
        6 => 5,   // F
        12 => 7,  // 7
        3 => 11,  // L
        9 => 13,  // J
        0 => 0,   // #
        _ => unreachable!(),
    }
}

fn is_connected(grid: &Grid) -> bool {
    let height = grid.len();
    let width = grid[0].len();

    let mut visited = vec![vec![false; width]; height];
    let mut stack = Vec::new();

    let mut total = 0;
    let mut reached = 0;

    // count traces and find starting position
    for y in 0..height {
        for x in 0..width {
            if grid[y][x] != [0] {
                total += 1;

                if stack.is_empty() {
                    stack.push((x, y));
                    visited[y][x] = true;
                }
            }
        }
    }

    // explore all potentially connected traces
    while let Some((x, y)) = stack.pop() {
        reached += 1;

        for (dx, dy, direction, opposite) in DIRECTIONS {
            let nx = x as isize + dx;
            let ny = y as isize + dy;

            if nx < 0
                || ny < 0
                || nx >= width as isize
                || ny >= height as isize
            {
                continue;
            }

            let nx = nx as usize;
            let ny = ny as usize;

            if visited[ny][nx] {
                continue;
            }

            let outgoing = grid[y][x]
                .iter()
                .any(|&shape| shape & direction != 0);

            let incoming = grid[ny][nx]
                .iter()
                .any(|&shape| shape & opposite != 0);

            if outgoing && incoming {
                visited[ny][nx] = true;
                stack.push((nx, ny));
            }
        }
    }

    reached == total
}

fn solve(mut grid: Grid) -> Option<Grid> {
    // propagate constraints
    if !repair_grid(&mut grid) {
        return None;
    }

    // reject disconnected circuits
    if !is_connected(&grid) {
        return None;
    }

    let mut target = None;
    let mut minimum = usize::MAX;

    // find tile with fewest possible shapes
    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            let count = grid[y][x].len();

            if count > 1 && count < minimum {
                minimum = count;
                target = Some((x, y));
            }
        }
    }

    // all tiles have been resolved
    let Some((x, y)) = target else {
        return Some(grid);
    };

    // try every remaining shape
    for &shape in &grid[y][x] {
        let mut candidate = grid.clone();

        candidate[y][x] = vec![shape];

        if let Some(solution) = solve(candidate) {
            return Some(solution);
        }
    }

    None
}

fn calculate_total(grid: &Grid) -> u64 {
    let mut total = 0;

    for (y, row) in grid.iter().enumerate() {
        for (x, possibilities) in row.iter().enumerate() {
            if possibilities.len() != 1 {
                continue;
            }

            let base_time = print_time(possibilities[0]);
            let factor = 1 + y as u64 + 1000 * x as u64;

            total += base_time * factor;
        }
    }

    total
}

pub fn part1(input: &str) -> u64 {
    let mut grid = parse_grid(input);

    assert!(repair_grid(&mut grid));

    calculate_total(&grid)
}

pub fn part2(input: &str) -> u64 {
    let grid = parse_grid(input);

    let solution = solve(grid)
        .expect("No valid circuit found");

    calculate_total(&solution)
}