// Advent of Code: Day 2, 2015
// https://adventofcode.com/2015/day/2

// Solution by: Michal Švrček

// Algorithm used: Direct Mathematical Computation

fn parse_dimensions(line: &str) -> (u64, u64, u64) {
    let mut dimensions = line.split('x');

    let l = dimensions.next().unwrap().parse().unwrap();
    let w = dimensions.next().unwrap().parse().unwrap();
    let h = dimensions.next().unwrap().parse().unwrap();

    (l, w, h)
}

pub fn part1(input: &str) -> u64 {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let (l, w, h) = parse_dimensions(line);
            
            let a = l * w;
            let b = w * h;
            let c = h * l;

            // calculate surface area
            let surface = 2 * (a + b + c);

            // find smallest side
            let slack = a.min(b).min(c);

            surface + slack
        })
        .sum()
}

pub fn part2(input: &str) -> u64 {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let (l, w, h) = parse_dimensions(line);

            // calculate smallest perimeter
            let perimeter = 2 * (l + w).min(w + h).min(l + h);

            //calculate ribbon for the bow
            let volume = l * w * h;

            perimeter + volume
        })
        .sum()
}