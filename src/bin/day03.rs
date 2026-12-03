use std::env;
use std::fs;
use std::io::{self, Read};

// I love structs btw
struct Grid {
    height: usize,
    width: usize,
    cells: Vec<bool>,
    row_trees: Vec<Vec<usize>>,
}

impl Grid {
    fn parse(input: &str) -> Self {
        let lines: Vec<&str> = input
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .collect();

        let height = lines.len();
        let width = lines.first().map_or(0, |line| line.len());
        let mut cells = vec![false; height * width];
        let mut row_trees = Vec::with_capacity(height);

        for (r, line) in lines.iter().enumerate() {
            assert_eq!(line.len(), width, "expected rectangular grid"); // Always expected, never unexpected
            let mut cols = Vec::new();
            for (c, b) in line.bytes().enumerate() {
                match b {
                    b'#' => {
                        cells[r * width + c] = true;
                        cols.push(c);
                    }
                    b'.' => {}
                    other => panic!("unexpected map character: {:?}", other as char), // I would be panicked too if i saw a different character
                }
            }
            row_trees.push(cols);
        }

        Self { // Self, is that me? I just write in case I forget the syntax, or for fun
            height,
            width,
            cells,
            row_trees,
        }
    }

    #[inline]
    fn is_tree(&self, r: usize, c: usize) -> bool {
        self.cells[r * self.width + c]
    }
}

fn part1(input: &str) -> u64 {
    let grid = Grid::parse(input);
    let mut count: u64 = 0;

    for r in 0..grid.height {
        let max_d = grid.height - 1 - r;
        if max_d == 0 {
            break;
        }

        let cols = &grid.row_trees[r];
        for i in 0..cols.len() {
            let c1 = cols[i];
            for &c2 in &cols[i + 1..] {
                let d = c2 - c1;
                if d > max_d {
                    break;
                }
                let r2 = r + d;
                if grid.is_tree(r2, c1) && grid.is_tree(r2, c2) {
                    count += 1;
                }
            }
        }
    }

    count
}

fn part2(input: &str) -> u64 {
    let grid = Grid::parse(input);
    if grid.height < 2 || grid.width < 2 {
        return 0;
    }

    let mut count: u64 = 0;

    for r1 in 0..grid.height - 1 {
        for &c1 in &grid.row_trees[r1] {
            let max_r2 = (grid.height - 2).min(r1 + c1);
            for r2 in r1..=max_r2 {
                let dr = r2 - r1;
                let c_d = c1 - dr;
                let max_c2 = c1 + (grid.height - r2);
                let cols2 = &grid.row_trees[r2];
                let start = cols2.partition_point(|&c| c <= c1);

                for &c2 in &cols2[start..] {
                    if c2 >= max_c2 {
                        break;
                    }
                    let dc = c2 - c1;
                    if grid.is_tree(r1 + dc, c_d) && grid.is_tree(r2 + dc, c2 - dr) {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}

fn read_input() -> io::Result<String> {
    if let Some(path) = env::args().nth(1) {
        return fs::read_to_string(path);
    }

    let default_path = "inputs/day03.txt";
    if let Ok(content) = fs::read_to_string(default_path) {
        return Ok(content);
    }

    let mut buffer = String::new();
    io::stdin().read_to_string(&mut buffer)?;
    Ok(buffer)
}

fn main() {
    let input = read_input().expect("failed to read puzzle input"); // Loser, cant even read a txt file
    if input.trim().is_empty() {
        eprintln!("No input provided. Save your input to inputs/day03.txt, pass a path as an argument, or pipe via stdin."); // In case you fork and run this on your machine, this will help you
        std::process::exit(1);
    }

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

// Should add a formatter for this test, but I'm lazy
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_one_square_examples() {
        let map1 = "\
#...#
.....
.....
.....
#...#
";
        let map2 = "\
.#..#
.....
.....
.#..#
.....
";
        let map3 = "\
.....
.....
.##..
.##..
.....
";
        let map4 = "\
#.###
.##.#
##.##
.#.#.
.##.#
";
        assert_eq!(part1(map1), 1);
        assert_eq!(part1(map2), 1);
        assert_eq!(part1(map3), 1);
        assert_eq!(part1(map4), 1);
    }

    #[test]
    fn test_part1_two_square_examples() {
        let map1 = "\
#..#
.##.
.##.
#..#
";
        let map2 = "\
#...#
.....
..#.#
.....
#.#.#
";
        let map3 = "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
";
        let map4 = "\
.##..
.##.#
.....
#.##.
..##.
";
        assert_eq!(part1(map1), 2);
        assert_eq!(part1(map2), 2);
        assert_eq!(part1(map3), 2);
        assert_eq!(part1(map4), 2);
    }

    #[test]
    fn test_part1_five_and_thirty_examples() {
        let map5 = "\
#.#.#
.....
#.#.#
.....
#.#.#
";
        let map30 = "\
#####
#####
#####
#####
#####
";
        assert_eq!(part1(map5), 5);
        assert_eq!(part1(map30), 30);
    }

    #[test]
    fn test_part2_one_square_examples() {
        let map1 = "\
#...#
.....
.....
.....
#...#
";
        let map2 = "\
.#...
....#
.....
#....
...#.
";
        let map3 = "\
..#..
.....
#...#
.....
..#..
";
        let map4 = "\
....#..
.......
#......
.......
......#
.......
..#....
";
        assert_eq!(part2(map1), 1);
        assert_eq!(part2(map2), 1);
        assert_eq!(part2(map3), 1);
        assert_eq!(part2(map4), 1);
    }

    #[test]
    fn test_part2_six_five_and_196_examples() {
        let map6_a = "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
";
        let map6_b = "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
";
        let map5 = "\
#.###
.##.#
##.##
.#.#.
.##.#
";
        let map196 = "\
#######
#######
#######
#######
#######
#######
#######
";
        assert_eq!(part2(map6_a), 6);
        assert_eq!(part2(map6_b), 6);
        assert_eq!(part2(map5), 5);
        assert_eq!(part2(map196), 196);
    }
}
