use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{self, Read};

// Untangling Christmas lights in Rust instead of touching grass
fn get_or_insert(
    id: u64,
    id_to_idx: &mut HashMap<u64, usize>,
    idx_to_id: &mut Vec<u64>,
    adj: &mut Vec<Vec<usize>>,
) -> usize {
    if let Some(&idx) = id_to_idx.get(&id) {
        idx
    } else {
        let idx = idx_to_id.len();
        id_to_idx.insert(id, idx);
        idx_to_id.push(id);
        adj.push(Vec::new());
        idx
    }
}

fn parse_graph(input: &str) -> (Vec<u64>, Vec<Vec<usize>>) {
    let mut id_to_idx: HashMap<u64, usize> = HashMap::new();
    let mut idx_to_id: Vec<u64> = Vec::new();
    let mut adj: Vec<Vec<usize>> = Vec::new();

    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (lhs, rhs) = line
            .split_once('-')
            .unwrap_or_else(|| panic!("invalid line: {line:?}"));
        let u_id: u64 = lhs
            .trim()
            .parse()
            .unwrap_or_else(|_| panic!("invalid light ID: {lhs:?}"));
        let u = get_or_insert(u_id, &mut id_to_idx, &mut idx_to_id, &mut adj);

        for part in rhs.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            let v_id: u64 = part
                .parse()
                .unwrap_or_else(|_| panic!("invalid neighbor ID: {part:?}"));
            let v = get_or_insert(v_id, &mut id_to_idx, &mut idx_to_id, &mut adj);
            if u != v {
                if !adj[u].contains(&v) {
                    adj[u].push(v);
                }
                if !adj[v].contains(&u) {
                    adj[v].push(u);
                }
            }
        }
    }

    (idx_to_id, adj)
}

fn reconstruct_grid(idx_to_id: &[u64], adj: &[Vec<usize>]) -> Vec<Vec<u64>> {
    let total = idx_to_id.len();
    assert!(total > 0, "graph must not be empty");

    let n = (total as f64).sqrt().round() as usize;
    assert_eq!(n * n, total, "expected a square grid, got {total} nodes");

    if n == 1 {
        return vec![vec![idx_to_id[0]]];
    }

    let mut grid = vec![vec![0usize; n]; n];
    let mut visited = vec![false; total];

    let start = adj
        .iter()
        .position(|neighbors| neighbors.len() == 2)
        .expect("expected a corner light with degree 2");

    grid[0][0] = start;
    visited[start] = true;

    let first_right = adj[start][0];
    grid[0][1] = first_right;
    visited[first_right] = true;

    // Walking along the top edge like a lost tourist
    for c in 2..n {
        let prev = grid[0][c - 1];
        let next = adj[prev]
            .iter()
            .copied()
            .find(|&nb| !visited[nb] && adj[nb].len() < 4)
            .expect("expected next top-edge light");
        grid[0][c] = next;
        visited[next] = true;
    }

    // Now fill the rest of the grid, please don't tangle again
    for r in 1..n {
        let above = grid[r - 1][0];
        let first = adj[above]
            .iter()
            .copied()
            .find(|&nb| !visited[nb])
            .expect("expected next left-edge light");
        grid[r][0] = first;
        visited[first] = true;

        for c in 1..n {
            let above = grid[r - 1][c];
            let left = grid[r][c - 1];
            let cell = adj[above]
                .iter()
                .copied()
                .find(|&nb| !visited[nb] && adj[left].contains(&nb))
                .expect("expected common neighbor for grid cell");
            grid[r][c] = cell;
            visited[cell] = true;
        }
    }

    grid.into_iter()
        .map(|row| row.into_iter().map(|idx| idx_to_id[idx]).collect())
        .collect()
}

fn find_pos(grid: &[Vec<u64>], target_id: u64) -> (i128, i128) {
    for (r, row) in grid.iter().enumerate() {
        for (c, &id) in row.iter().enumerate() {
            if id == target_id {
                return (r as i128, c as i128);
            }
        }
    }
    panic!("light ID {target_id} not found in grid");
}

fn locate_light(
    grid: &[Vec<u64>],
    anchors: [(u64, (i128, i128)); 3],
    target_id: u64,
) -> (i128, i128) {
    let (r1, c1) = find_pos(grid, anchors[0].0);
    let (r2, c2) = find_pos(grid, anchors[1].0);
    let (r3, c3) = find_pos(grid, anchors[2].0);

    let (x1, y1) = anchors[0].1;
    let (x2, y2) = anchors[1].1;
    let (x3, y3) = anchors[2].1;

    let dr2 = r2 - r1;
    let dc2 = c2 - c1;
    let dr3 = r3 - r1;
    let dc3 = c3 - c1;

    let dx2 = x2 - x1;
    let dy2 = y2 - y1;
    let dx3 = x3 - x1;
    let dy3 = y3 - y1;

    let det = dr2 * dc3 - dr3 * dc2;
    assert!(det != 0, "anchor lights must not be collinear");

    // Linear algebra jumpscare!! Determinant goes brrr
    let num_a = dx2 * dc3 - dx3 * dc2;
    let num_b = dr2 * dx3 - dr3 * dx2;
    let num_d = dy2 * dc3 - dy3 * dc2;
    let num_e = dr2 * dy3 - dr3 * dy2;

    assert_eq!(
        num_a * num_b + num_d * num_e,
        0,
        "transformation is not orthogonal"
    );
    assert_eq!(
        num_a * num_a + num_d * num_d,
        num_b * num_b + num_e * num_e,
        "transformation does not preserve square side lengths"
    );

    let (rt, ct) = find_pos(grid, target_id);
    let drt = rt - r1;
    let dct = ct - c1;

    let num_x = num_a * drt + num_b * dct;
    let num_y = num_d * drt + num_e * dct;
    assert_eq!(num_x % det, 0, "target x coordinate is not an integer");
    assert_eq!(num_y % det, 0, "target y coordinate is not an integer");

    (x1 + num_x / det, y1 + num_y / det)
}

fn part1(input: &str) -> u64 {
    let (idx_to_id, adj) = parse_graph(input);
    let grid = reconstruct_grid(&idx_to_id, &adj);
    let n = grid.len();
    assert!(
        n % 2 == 1,
        "expected odd grid dimension for exact middle, got {n}"
    );
    grid[n / 2][n / 2]
}

fn part2(input: &str) -> String {
    let (idx_to_id, adj) = parse_graph(input);
    let grid = reconstruct_grid(&idx_to_id, &adj);
    let (x, y) = locate_light(
        &grid,
        [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))],
        2026,
    );
    format!("{x},{y}")
}

fn read_input() -> io::Result<String> {
    if let Some(path) = env::args().nth(1) {
        return fs::read_to_string(path);
    }

    let default_path = "inputs/day06.txt";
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
        eprintln!("No input provided. Save your input to inputs/day06.txt, pass a path as an argument, or pipe via stdin.");
        std::process::exit(1);
    }

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

    #[test]
    fn test_part1_example() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    #[test]
    fn test_part2_example() {
        let (idx_to_id, adj) = parse_graph(EXAMPLE);
        let grid = reconstruct_grid(&idx_to_id, &adj);
        let coords = locate_light(
            &grid,
            [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))],
            7,
        );
        assert_eq!(coords, (12, 22));
    }

    #[test]
    fn test_part2_rotated_and_flipped_5x5() {
        // Spinning and flipping the grid like a pancake, hope it lands right xD
        let mut lines = Vec::new();
        for r in 0..5usize {
            for c in 0..5usize {
                let id = r * 5 + c + 1;
                let mut nbs = Vec::new();
                if r + 1 < 5 {
                    nbs.push(((r + 1) * 5 + c + 1).to_string());
                }
                if c + 1 < 5 {
                    nbs.push((r * 5 + (c + 1) + 1).to_string());
                }
                if !nbs.is_empty() {
                    lines.push(format!("{id}-{}", nbs.join(",")));
                }
            }
        }
        let input = lines.join("\n");
        let (idx_to_id, adj) = parse_graph(&input);
        let grid = reconstruct_grid(&idx_to_id, &adj);

        let world = |r: i128, c: i128| (100 + 3 * r + 4 * c, -50 + 4 * r - 3 * c);
        let coords = locate_light(
            &grid,
            [(1, world(0, 0)), (8, world(1, 2)), (21, world(4, 0))],
            19,
        );
        assert_eq!(coords, world(3, 3));
    }

    #[test]
    fn test_5x5_grid() {
        // Quick 5x5 sanity check before I lose my mind
        let mut lines = Vec::new();
        for r in 0..5usize {
            for c in 0..5usize {
                let id = r * 5 + c + 1;
                let mut nbs = Vec::new();
                if r + 1 < 5 {
                    nbs.push(((r + 1) * 5 + c + 1).to_string());
                }
                if c + 1 < 5 {
                    nbs.push((r * 5 + (c + 1) + 1).to_string());
                }
                if !nbs.is_empty() {
                    lines.push(format!("{id}-{}", nbs.join(",")));
                }
            }
        }
        let input = lines.join("\n");
        assert_eq!(part1(&input), 13);
    }
}
