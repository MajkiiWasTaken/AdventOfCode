// Advent of Code: Day 10, 2026
// https://adventofcode.com/2026/day/10

// Solution by: Michal Švrček

// Part 1: Breadth-First Search (BFS)
// Part 2: A* Search

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

type Point = (usize, usize);
type Grid = Vec<Vec<char>>;
type State = Vec<usize>;

const DIRECTIONS: [(isize, isize); 4] = [
    (0, -1),
    (0, 1),
    (-1, 0),
    (1, 0),
];

fn parse_grid(input: &str) -> Grid {
    input
        .lines()
        .map(|line| line.chars().collect())
        .collect()
}

fn find_robots(grid: &Grid) -> Vec<Point> {
    let mut robots = Vec::new();

    for (y, row) in grid.iter().enumerate() {
        for (x, &tile) in row.iter().enumerate() {
            if tile == '@' {
                robots.push((x, y));
            }
        }
    }

    robots
}

fn bfs(grid: &Grid, start: Point) -> u64 {
    let height = grid.len();
    let width = grid[0].len();

    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();

    visited.insert(start);
    queue.push_back((start, 0u64));

    // find shortest path to shelter
    while let Some(((x, y), distance)) = queue.pop_front() {
        if grid[y][x] == 'S' {
            return distance;
        }

        for (dx, dy) in DIRECTIONS {
            let nx = x as isize + dx;
            let ny = y as isize + dy;

            // check grid boundaries
            if nx < 0
                || ny < 0
                || nx >= width as isize
                || ny >= height as isize
            {
                continue;
            }

            let next = (nx as usize, ny as usize);

            // avoid crystals
            if grid[next.1][next.0] == '#' {
                continue;
            }

            // visit previously unexplored tiles
            if visited.insert(next) {
                queue.push_back((next, distance + 1));
            }
        }
    }

    panic!("Shelter not found");
}

fn solve_region(input: &str) -> u64 {
    let grid = parse_grid(input);
    let robots = find_robots(&grid);

    // sum shortest paths of all robots
    robots
        .iter()
        .map(|&robot| bfs(&grid, robot))
        .sum()
}

fn calculate_distances(grid: &Grid) -> Vec<u64> {
    let height = grid.len();
    let width = grid[0].len();

    let mut distances = vec![u64::MAX; width * height];
    let mut queue = VecDeque::new();

    // initialize BFS from all shelters
    for y in 0..height {
        for x in 0..width {
            if grid[y][x] == 'S' {
                let position = y * width + x;

                distances[position] = 0;
                queue.push_back(position);
            }
        }
    }

    // calculate shortest distances to shelters
    while let Some(position) = queue.pop_front() {
        let x = position % width;
        let y = position / width;

        for (dx, dy) in DIRECTIONS {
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

            if grid[ny][nx] == '#' {
                continue;
            }

            let next = ny * width + nx;

            if distances[next] != u64::MAX {
                continue;
            }

            distances[next] = distances[position] + 1;
            queue.push_back(next);
        }
    }

    distances
}

fn calculate_transitions(grid: &Grid) -> Vec<[usize; 4]> {
    let height = grid.len();
    let width = grid[0].len();

    let mut transitions = vec![[0usize; 4]; width * height];

    // precompute all possible movements
    for y in 0..height {
        for x in 0..width {
            let position = y * width + x;

            transitions[position] = [position; 4];

            if grid[y][x] == '#' {
                continue;
            }

            for (direction, &(dx, dy)) in DIRECTIONS.iter().enumerate() {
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

                if grid[ny][nx] == '#' {
                    continue;
                }

                transitions[position][direction] = ny * width + nx;
            }
        }
    }

    transitions
}

fn heuristic(state: &State, distances: &[u64]) -> u64 {
    // distance of the robot farthest from its shelter
    state
        .iter()
        .map(|&position| distances[position])
        .max()
        .unwrap_or(0)
}

fn move_robots(
    state: &State,
    transitions: &[[usize; 4]],
    direction: usize,
) -> State {
    state
        .iter()
        .map(|&position| transitions[position][direction])
        .collect()
}

fn solve_broadcast(input: &str) -> u64 {
    let grid = parse_grid(input);
    let width = grid[0].len();

    let distances = calculate_distances(&grid);
    let transitions = calculate_transitions(&grid);

    // convert robot positions into linear indices
    let initial_state: State = find_robots(&grid)
        .iter()
        .map(|&(x, y)| y * width + x)
        .collect();

    // priority queue: (estimated total cost, remaining cost, state)
    let mut queue = BinaryHeap::new();

    // lowest known instruction count for each state
    let mut costs: HashMap<State, u64> = HashMap::new();

    let initial_heuristic = heuristic(&initial_state, &distances);

    assert_ne!(
        initial_heuristic,
        u64::MAX,
        "Robot cannot reach any shelter"
    );

    costs.insert(initial_state.clone(), 0);

    queue.push(Reverse((
        initial_heuristic,
        initial_heuristic,
        initial_state,
    )));

    // A* search
    while let Some(Reverse((estimated, remaining, state))) = queue.pop() {
        let distance = estimated - remaining;

        // ignore outdated queue entries
        if costs.get(&state).copied() != Some(distance) {
            continue;
        }

        // all robots are in shelters
        if remaining == 0 {
            return distance;
        }

        // broadcast each possible instruction
        for direction in 0..4 {
            let next = move_robots(
                &state,
                &transitions,
                direction,
            );

            // ignore instructions that move no robots
            if next == state {
                continue;
            }

            let next_distance = distance + 1;

            // ignore previously discovered better paths
            if let Some(&known_cost) = costs.get(&next) {
                if known_cost <= next_distance {
                    continue;
                }
            }

            let next_heuristic = heuristic(&next, &distances);

            if next_heuristic == u64::MAX {
                continue;
            }

            let next_estimated = next_distance + next_heuristic;

            costs.insert(next.clone(), next_distance);

            queue.push(Reverse((
                next_estimated,
                next_heuristic,
                next,
            )));
        }
    }

    panic!("No valid broadcast sequence found");
}

pub fn part1(input: &str) -> u128 {
    let input = input.replace("\r\n", "\n");

    input
        .split("\n\n")
        .filter(|region| !region.trim().is_empty())
        .map(|region| solve_region(region) as u128)
        .product()
}

pub fn part2(input: &str) -> u128 {
    let input = input.replace("\r\n", "\n");

    input
        .split("\n\n")
        .filter(|region| !region.trim().is_empty())
        .map(|region| solve_broadcast(region) as u128)
        .product()
}