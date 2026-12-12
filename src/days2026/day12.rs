// Advent of Code: Day 12, 2026
// https://adventofcode.com/2026/day/12

// Solution by: Michal Švrček

// Algorithms used: Hierarchical Graph Compression,
//                  Dynamic Programming, Dijkstra's Algorithm

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

type Point = (usize, usize);
type Grid = Vec<Vec<char>>;
type Edges = HashMap<usize, u64>;

struct Room {
    recursive: Grid,
    mundane: Grid,
}

#[derive(Default)]
struct Graph {
    edges: Vec<Edges>,
    ports: Vec<Option<Point>>,
}

impl Graph {
    fn add_node(&mut self, port: Option<Point>) -> usize {
        let id = self.edges.len();

        self.edges.push(HashMap::new());
        self.ports.push(port);

        id
    }

    fn add_edge(&mut self, a: usize, b: usize, weight: u64) {
        if a == b {
            return;
        }

        let weight = self.edges[a]
            .get(&b)
            .copied()
            .unwrap_or(u64::MAX)
            .min(weight);

        self.edges[a].insert(b, weight);
        self.edges[b].insert(a, weight);
    }
}

fn parse_rooms(input: &str) -> HashMap<char, Room> {
    let mut rooms = HashMap::new();

    let lines: Vec<&str> = input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();

    let mut index = 0;

    while index < lines.len() {
        let header = lines[index];

        let name = if let Some((_, rest)) = header.split_once('"') {
            rest.chars().next().unwrap()
        } else {
            header.chars().next().unwrap()
        };

        index += 1;

        // determine recursive template size
        let size = lines[index].chars().count();

        let recursive: Grid = lines[index..index + size]
            .iter()
            .map(|line| line.chars().collect())
            .collect();

        index += size;

        // determine mundane room size
        let size = lines[index].chars().count();

        let mundane: Grid = lines[index..index + size]
            .iter()
            .map(|line| line.chars().collect())
            .collect();

        index += size;

        rooms.insert(
            name,
            Room {
                recursive,
                mundane,
            },
        );
    }

    rooms
}

fn is_boundary(x: usize, y: usize, size: usize) -> bool {
    x == 0 || y == 0 || x == size - 1 || y == size - 1
}

fn compress_graph(mut graph: Graph) -> Graph {
    let count = graph.edges.len();

    let mut active = vec![true; count];
    let mut queue = VecDeque::new();

    // find removable internal vertices
    for id in 0..count {
        if graph.ports[id].is_none() && graph.edges[id].len() <= 2 {
            queue.push_back(id);
        }
    }

    // remove dead ends and contract corridors
    while let Some(id) = queue.pop_front() {
        if !active[id]
            || graph.ports[id].is_some()
            || graph.edges[id].len() > 2
        {
            continue;
        }

        let neighbors: Vec<(usize, u64)> = graph.edges[id]
            .iter()
            .map(|(&neighbor, &weight)| (neighbor, weight))
            .collect();

        active[id] = false;
        graph.edges[id].clear();

        for &(neighbor, _) in &neighbors {
            graph.edges[neighbor].remove(&id);
        }

        // replace two edges with one weighted edge
        if neighbors.len() == 2 {
            let (a, weight_a) = neighbors[0];
            let (b, weight_b) = neighbors[1];

            graph.add_edge(a, b, weight_a + weight_b);
        }

        for &(neighbor, _) in &neighbors {
            if graph.ports[neighbor].is_none()
                && graph.edges[neighbor].len() <= 2
            {
                queue.push_back(neighbor);
            }
        }
    }

    // identify connected components
    let mut visited = vec![false; count];

    for start in 0..count {
        if !active[start] || visited[start] {
            continue;
        }

        let mut stack = vec![start];
        let mut component = Vec::new();
        let mut port_count = 0;

        visited[start] = true;

        while let Some(id) = stack.pop() {
            component.push(id);

            if graph.ports[id].is_some() {
                port_count += 1;
            }

            for &neighbor in graph.edges[id].keys() {
                if active[neighbor] && !visited[neighbor] {
                    visited[neighbor] = true;
                    stack.push(neighbor);
                }
            }
        }

        // discard components without useful connections
        if port_count < 2 {
            for id in component {
                active[id] = false;
            }
        }
    }

    // rebuild compact graph
    let mut result = Graph::default();
    let mut mapping = vec![usize::MAX; count];

    for id in 0..count {
        if active[id] {
            mapping[id] = result.add_node(graph.ports[id]);
        }
    }

    for id in 0..count {
        if !active[id] {
            continue;
        }

        for (&neighbor, &weight) in &graph.edges[id] {
            if active[neighbor] && id < neighbor {
                result.add_edge(
                    mapping[id],
                    mapping[neighbor],
                    weight,
                );
            }
        }
    }

    result
}

fn build_mundane(grid: &Grid) -> Graph {
    let size = grid.len();

    let mut graph = Graph::default();
    let mut positions = HashMap::new();

    // create vertices for walkable tiles
    for (y, row) in grid.iter().enumerate() {
        for (x, &tile) in row.iter().enumerate() {
            if tile != '.' {
                continue;
            }

            let port = if is_boundary(x, y, size) {
                Some((x, y))
            } else {
                None
            };

            let id = graph.add_node(port);

            positions.insert((x, y), id);
        }
    }

    // connect adjacent tiles
    for (&(x, y), &id) in &positions {
        for next in [(x + 1, y), (x, y + 1)] {
            if let Some(&neighbor) = positions.get(&next) {
                graph.add_edge(id, neighbor, 1);
            }
        }
    }

    compress_graph(graph)
}

fn build_recursive(
    template: &Grid,
    previous: &HashMap<char, Graph>,
    child_size: usize,
) -> Graph {
    let size = template.len() * child_size;

    let mut graph = Graph::default();
    let mut positions = HashMap::new();

    // insert compressed child rooms
    for (y, row) in template.iter().enumerate() {
        for (x, &name) in row.iter().enumerate() {
            let child = &previous[&name];

            let offset = graph.edges.len();

            // copy vertices
            for port in &child.ports {
                let global = port.map(|(px, py)| {
                    (
                        x * child_size + px,
                        y * child_size + py,
                    )
                });

                let boundary = global.filter(|&(px, py)| {
                    is_boundary(px, py, size)
                });

                let id = graph.add_node(boundary);

                if let Some(point) = global {
                    positions.insert(point, id);
                }
            }

            // copy weighted edges
            for (id, edges) in child.edges.iter().enumerate() {
                for (&neighbor, &weight) in edges {
                    if id < neighbor {
                        graph.add_edge(
                            offset + id,
                            offset + neighbor,
                            weight,
                        );
                    }
                }
            }
        }
    }

    // connect neighboring rooms through their doorways
    for (&(x, y), &id) in &positions {
        for (nx, ny) in [(x + 1, y), (x, y + 1)] {
            let same_room = x / child_size == nx / child_size
                && y / child_size == ny / child_size;

            if same_room {
                continue;
            }

            if let Some(&neighbor) = positions.get(&(nx, ny)) {
                graph.add_edge(id, neighbor, 1);
            }
        }
    }

    compress_graph(graph)
}

fn shortest_path(graph: &Graph, size: usize) -> u64 {
    let mut distances = vec![u64::MAX; graph.edges.len()];
    let mut queue = BinaryHeap::new();

    // initialize all entrances on the left side
    for (id, port) in graph.ports.iter().enumerate() {
        if let Some((0, _)) = port {
            distances[id] = 0;
            queue.push(Reverse((0u64, id)));
        }
    }

    // multi-source Dijkstra
    while let Some(Reverse((distance, id))) = queue.pop() {
        if distance != distances[id] {
            continue;
        }

        // check whether the right side has been reached
        if let Some((x, _)) = graph.ports[id] {
            if x == size - 1 {
                return distance;
            }
        }

        // explore weighted connections
        for (&neighbor, &weight) in &graph.edges[id] {
            let next_distance = distance + weight;

            if next_distance < distances[neighbor] {
                distances[neighbor] = next_distance;

                queue.push(Reverse((
                    next_distance,
                    neighbor,
                )));
            }
        }
    }

    panic!("No path through workshop found");
}

fn solve(input: &str, expansions: usize) -> u64 {
    let rooms = parse_rooms(input);

    let template_size = rooms[&'T'].recursive.len();
    let mut size = rooms[&'T'].mundane.len();

    let mut graphs: HashMap<char, Graph> = rooms
        .iter()
        .map(|(&name, room)| {
            (name, build_mundane(&room.mundane))
        })
        .collect();

    // build each recursive level using cached child graphs
    for _ in 0..=expansions {
        let mut next = HashMap::new();

        for (&name, room) in &rooms {
            let graph = build_recursive(
                &room.recursive,
                &graphs,
                size,
            );

            next.insert(name, graph);
        }

        graphs = next;
        size *= template_size;
    }

    shortest_path(&graphs[&'T'], size)
}

pub fn part1(input: &str) -> u64 {
    solve(input, 8)
}

pub fn part2(_input: &str) -> &'static str {
    "Merry Christmas! Advent of Code 2026 completed!"
}