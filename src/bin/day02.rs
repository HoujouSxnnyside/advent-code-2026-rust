use std::env;
use std::fs;
use std::io::{self, Read};

// Dear diary, today i try to run cargo "bun" --bin day02 instead of "run" kmkm

fn color_index(b: u8) -> u8 {
    match b {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        other => panic!("unexpected waypoint color: {:?}", other as char),
    }
}

fn part1(input: &str) -> u64 {
    let mut current: u8 = 0; // starts at red ('r') like Rust
    let mut total_distance: u64 = 0;

    for b in input.bytes().filter(|b| !b.is_ascii_whitespace()) {
        let target = color_index(b);
        let step = ((target + 5 - current) % 6) + 1;
        total_distance += u64::from(step);
        current = target;
    }

    total_distance
}

fn part2(input: &str) -> u64 {
    let mut counts = [0u64; 6];
    for b in input.bytes().filter(|b| !b.is_ascii_whitespace()) {
        counts[usize::from(color_index(b))] += 1;
    }

    let mut current: usize = 0; // starts at red ('r')
    let mut total_distance: u64 = 0;

    loop {
        let mut best: Option<(usize, u64)> = None;
        for step in (1..=6u64).rev() {
            let target = (current + (step as usize % 6)) % 6;
            if counts[target] > 0 {
                best = Some((target, step));
                break;
            }
        }

        let Some((target, step)) = best else {
            break;
        };

        let count = counts[target];
        total_distance += step + (count - 1) * 6;
        counts[target] = 0;
        current = target;
    }

    total_distance
}

fn read_input() -> io::Result<String> {
    if let Some(path) = env::args().nth(1) {
        return fs::read_to_string(path);
    }

    let default_path = "inputs/day02.txt";
    if let Ok(content) = fs::read_to_string(default_path) {
        return Ok(content);
    }

    let mut buffer = String::new();
    io::stdin().read_to_string(&mut buffer)?;
    Ok(buffer)
}

fn main() {
    let input = read_input().expect("failed to read puzzle input"); // Well, well, in case i forget to put the file
    if input.trim().is_empty() {
        eprintln!("No input provided. Save your input to inputs/day02.txt, pass a path as an argument, or pipe via stdin.");
        std::process::exit(1);
    }

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

// Dont forget the good test buddy
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_examples() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn test_part2_examples() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
