use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{self, Read};

// OMG, Its time to remember primary school math xDD

fn parse_ids(input: &str) -> Vec<u64> {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| line.parse::<u64>().expect("valid integer ID"))
        .collect()
}

fn sorted_frequencies(input: &str) -> Vec<(u64, usize)> {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for id in parse_ids(input) {
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut freqs: Vec<(u64, usize)> = counts.into_iter().collect();
    freqs.sort_unstable_by(|a, b| b.1.cmp(&a.1).then_with(|| b.0.cmp(&a.0)));
    assert!(freqs.len() >= 3, "expected at least 3 distinct IDs");
    freqs
}

fn part1(input: &str) -> u128 {
    sorted_frequencies(input)
        .iter()
        .take(3)
        .map(|&(id, _)| u128::from(id))
        .product()
}

// God bless u, rev function HAHAHHA

fn part2(input: &str) -> u128 {
    sorted_frequencies(input)
        .iter()
        .rev()
        .take(3)
        .map(|&(id, _)| u128::from(id))
        .product()
}

fn read_input() -> io::Result<String> {
    if let Some(path) = env::args().nth(1) {
        return fs::read_to_string(path);
    }

    // Well, this only will work on my machine xD
    // So goodbye, to reproducible builds HAHAHAH
    let default_path = "inputs/day01.txt";
    if let Ok(content) = fs::read_to_string(default_path) {
        return Ok(content);
    }

    let mut buffer = String::new();
    io::stdin().read_to_string(&mut buffer)?;
    Ok(buffer)
}

// I love u main ()_()
fn main() {
    let input = read_input().expect("failed to read puzzle input");
    if input.trim().is_empty() {
        eprintln!("No input provided. Save your input to inputs/day01.txt, pass a path as an argument, or pipe via stdin.");
        std::process::exit(1);
    }

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

// HAHAHAHAHAH time to test this thing :D
#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn test_part1_example() {
        assert_eq!(part1(EXAMPLE), 186_276);
    }

    #[test]
    fn test_part2_example() {
        assert_eq!(part2(EXAMPLE), 193_050);
    }
}
