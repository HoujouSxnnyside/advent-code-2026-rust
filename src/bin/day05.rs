use std::collections::HashSet;
use std::env;
use std::fs;
use std::io::{self, Read};

// Who designs a microwave with an [oct] button?! Probably the same guy who uses tabs vs spaces
#[derive(Debug, Clone)]
enum Button {
    Append { pow10: u128, value: u128 },
    Mul(u128),
    Div(u128),
    Replace { from: String, to: String },
    Oct,
    Bksp,
}

impl Button {
    fn parse(token: &str) -> Self {
        let inner = token
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .unwrap_or_else(|| panic!("invalid button token: {token:?}"));

        if inner == "oct" {
            Self::Oct
        } else if inner == "bksp" {
            Self::Bksp
        } else if let Some(rest) = inner.strip_prefix('*') {
            let factor = rest
                .parse::<u128>()
                .unwrap_or_else(|_| panic!("invalid multiplier button: {token:?}"));
            Self::Mul(factor)
        } else if let Some(rest) = inner.strip_prefix('/') {
            let divisor = rest
                .parse::<u128>()
                .unwrap_or_else(|_| panic!("invalid divisor button: {token:?}"));
            assert!(divisor > 0, "divisor must be positive: {token:?}");
            Self::Div(divisor)
        } else if let Some((from, to)) = inner.split_once("->") {
            Self::Replace {
                from: from.to_string(),
                to: to.to_string(),
            }
        } else {
            let value = inner
                .parse::<u128>()
                .unwrap_or_else(|_| panic!("invalid append button: {token:?}"));
            let pow10 = 10u128
                .checked_pow(inner.len() as u32)
                .unwrap_or_else(|| panic!("append button too wide: {token:?}"));
            Self::Append { pow10, value }
        }
    }

    fn apply(&self, value: u128) -> u128 {
        match self {
            Self::Append { pow10, value: add } => value
                .checked_mul(*pow10)
                .and_then(|v| v.checked_add(*add))
                .expect("overflow during append"),
            Self::Mul(factor) => value.checked_mul(*factor).expect("overflow during multiply"),
            Self::Div(divisor) => value / *divisor,
            Self::Replace { from, to } => {
                let replaced = value.to_string().replace(from, to);
                replaced
                    .parse::<u128>()
                    .unwrap_or_else(|_| panic!("invalid number after replace: {replaced:?}"))
            }
            Self::Oct => to_octal_digits(value),
            Self::Bksp => value / 10,
        }
    }
}

fn to_octal_digits(mut v: u128) -> u128 {
    let mut result = 0u128;
    let mut mult = 1u128;
    while v > 0 {
        result = result
            .checked_add((v % 8).checked_mul(mult).expect("overflow during oct"))
            .expect("overflow during oct");
        v /= 8;
        if v > 0 {
            mult = mult.checked_mul(10).expect("overflow during oct");
        }
    }
    result
}

fn parse_buttons(input: &str) -> Vec<Button> {
    input.split_whitespace().map(Button::parse).collect()
}

fn reachable_sum(buttons: &[Button], max_presses: usize) -> u128 {
    let mut visited: HashSet<u128> = HashSet::new();
    visited.insert(0);
    let mut frontier = vec![0u128];

    for _ in 0..max_presses {
        let mut next_frontier = Vec::new();
        for &val in &frontier {
            for button in buttons {
                let next = button.apply(val);
                if visited.insert(next) {
                    next_frontier.push(next);
                }
            }
        }
        frontier = next_frontier;
        if frontier.is_empty() {
            break;
        }
    }

    visited.into_iter().sum()
}

fn part1(input: &str) -> u128 {
    let buttons = parse_buttons(input);
    reachable_sum(&buttons, 3)
}

fn part2(input: &str) -> u128 {
    const MAX_VALUE: usize = 9999; // Anything above 9999 voids the microwave warranty xD

    let buttons = parse_buttons(input);
    let mut visited = [false; MAX_VALUE + 1];
    visited[0] = true;
    let mut stack = vec![0usize];

    while let Some(val) = stack.pop() {
        for button in &buttons {
            let next = button.apply(val as u128);
            if next <= MAX_VALUE as u128 {
                let next = next as usize;
                if !visited[next] {
                    visited[next] = true;
                    stack.push(next);
                }
            }
        }
    }

    visited
        .iter()
        .enumerate()
        .filter_map(|(v, &seen)| seen.then_some(v as u128))
        .sum()
}

fn read_input() -> io::Result<String> {
    if let Some(path) = env::args().nth(1) {
        return fs::read_to_string(path);
    }

    let default_path = "inputs/day05.txt";
    if let Ok(content) = fs::read_to_string(default_path) {
        return Ok(content);
    }

    let mut buffer = String::new();
    io::stdin().read_to_string(&mut buffer)?;
    Ok(buffer)
}

fn main() {
    let input = read_input().expect("failed to read puzzle input");
    if input.trim().is_empty() {
        eprintln!("No input provided. Save your input to inputs/day05.txt, pass a path as an argument, or pipe via stdin.");
        std::process::exit(1);
    }

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

// Let's see if our fancy microwave explodes or passes tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_individual_buttons() {
        assert_eq!(Button::parse("[3]").apply(0), 3);
        assert_eq!(Button::parse("[3]").apply(3), 33);
        assert_eq!(Button::parse("[*11]").apply(0), 0);
        assert_eq!(Button::parse("[*11]").apply(123), 1353);
        assert_eq!(Button::parse("[/7]").apply(118), 16);
        assert_eq!(Button::parse("[/7]").apply(16), 2);
        assert_eq!(Button::parse("[1->8]").apply(101), 808);
        assert_eq!(Button::parse("[0->8]").apply(0), 8);
        assert_eq!(Button::parse("[oct]").apply(123), 173);
        assert_eq!(Button::parse("[oct]").apply(173), 255);
        assert_eq!(Button::parse("[bksp]").apply(26), 2);
        assert_eq!(Button::parse("[bksp]").apply(2), 0);
        assert_eq!(Button::parse("[bksp]").apply(0), 0);
    }

    #[test]
    fn test_part1_example() {
        let example = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(part1(example), 4268);
    }

    #[test]
    fn test_part2_example() {
        let example = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(part2(example), 35_332_647);
    }
}
