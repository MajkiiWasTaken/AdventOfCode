// Advent of Code: Day 6, 2026
// https://adventofcode.com/2026/day/6

// Solution by: Michal Švrček

// Part 1: Breadth-First Search (BFS)
// Part 2: BFS and Geometric Transformations

use std::collections::{HashMap, HashSet, VecDeque};

type Graph = HashMap<u64, HashSet<u64>>;

fn parse_graph(input: &str) -> Graph {
    let mut graph = Graph::new();

    // parse wire connections
    for line in input.lines() {
        let (from, connections) = line.split_once('-').unwrap();
        let from: u64 = from.trim().parse().unwrap();

        for connection in connections.split(',') {
            let to: u64 = connection.trim().parse().unwrap();

            // store connections in both directions
            graph.entry(from).or_default().insert(to);
            graph.entry(to).or_default().insert(from);
        }
    }

    graph
}

fn bfs(graph: &Graph, start: u64) -> HashMap<u64, u64> {
    let mut distances = HashMap::new();
    let mut queue = VecDeque::new();

    distances.insert(start, 0);
    queue.push_back(start);

    // calculate distances from starting node
    while let Some(current) = queue.pop_front() {
        let distance = distances[&current];

        for &neighbor in &graph[&current] {
            if distances.contains_key(&neighbor) {
                continue;
            }

            distances.insert(neighbor, distance + 1);
            queue.push_back(neighbor);
        }
    }

    distances
}

pub fn part1(input: &str) -> u64 {
    let graph = parse_graph(input);

    // find all four corners
    let corners: Vec<u64> = graph.iter().filter(|(_, neighbors)| neighbors.len() == 2).map(|(&id, _)| id).collect();

    // calculate distances from each corner
    let distances: Vec<HashMap<u64, u64>> = corners
        .iter()
        .map(|&corner| bfs(&graph, corner))
        .collect();

    // find node equally distant from all corners
    for &id in graph.keys() {
        let distance = distances[0][&id];

        if distances.iter().all(|map| map[&id] == distance) {
            return id;
        }
    }

    panic!("Center not found");
}

fn transform(x: i64, y: i64, rotation: usize) -> (i64, i64) {
    match rotation {
        0 => (x, y),
        1 => (-y, x),
        2 => (-x, -y),
        3 => (y, -x),
        4 => (-x, y),
        5 => (y, x),
        6 => (x, -y),
        7 => (-y, -x),
        _ => unreachable!(),
    }
}

pub fn part2(input: &str) -> String {
    let graph = parse_graph(input);

    // find all four corners
    let corners: Vec<u64> = graph.iter().filter(|(_, neighbors)| neighbors.len() == 2).map(|(&id, _)| id).collect();

    // select first corner
    let corner_a = corners[0];
    let distances_a = bfs(&graph, corner_a);

    // find nearest corner
    let corner_b = corners.iter().copied().filter(|&id| id != corner_a).min_by_key(|id| distances_a[id]).unwrap();

    let distances_b = bfs(&graph, corner_b);
    let side = distances_a[&corner_b] as i64;

    // reconstruct grid coordinates
    let mut coordinates: HashMap<u64, (i64, i64)> = HashMap::new();

    for &id in graph.keys() {
        let a = distances_a[&id] as i64;
        let b = distances_b[&id] as i64;

        let x = (a - b + side) / 2;
        let y = a - x;

        coordinates.insert(id, (x, y));
    }

    // required reference coordinates
    let reference1 = (47, 30);
    let reference2 = (29, 59);
    let reference3 = (56, 35);

    // try all possible orientations
    for rotation in 0..8 {
        let (x1, y1) = coordinates[&1];
        let (x2, y2) = coordinates[&2];
        let (x3, y3) = coordinates[&3];

        let p1 = transform(x1, y1, rotation);
        let p2 = transform(x2, y2, rotation);
        let p3 = transform(x3, y3, rotation);

        // calculate grid offset
        let offset_x = reference1.0 - p1.0;
        let offset_y = reference1.1 - p1.1;

        // apply offset to reference lights
        let p2 = (p2.0 + offset_x, p2.1 + offset_y);
        let p3 = (p3.0 + offset_x, p3.1 + offset_y);

        // check correct orientation
        if p2 == reference2 && p3 == reference3 {
            let (x, y) = coordinates[&2026];
            let target = transform(x, y, rotation);

            let result_x = target.0 + offset_x;
            let result_y = target.1 + offset_y;

            return format!("{},{}", result_x, result_y);
        }
    }

    panic!("Correct grid orientation not found");
}