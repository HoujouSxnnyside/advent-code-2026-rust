use std::collections::{HashMap, HashSet, VecDeque};
use std::env;
use std::fs;
use std::io::{self, Read};

// Two giant primes because floating point numbers have trust issues HAHAHA
const P1: u128 = (1u128 << 61) - 1;
const P2: u128 = 1_000_000_007;

#[derive(Debug, Clone, Copy)]
enum Rule {
    Offset {
        dst: usize,
        src: usize,
        dx: i128,
        dy: i128,
    },
    Midpoint {
        mid: usize,
        a: usize,
        b: usize,
    },
}

fn parse_pair(s: &str) -> (i128, i128) {
    let (x, y) = s
        .split_once(',')
        .unwrap_or_else(|| panic!("invalid coordinate pair: {s:?}"));
    let x = x
        .trim()
        .parse::<i128>()
        .unwrap_or_else(|_| panic!("invalid x value: {x:?}"));
    let y = y
        .trim()
        .parse::<i128>()
        .unwrap_or_else(|_| panic!("invalid y value: {y:?}"));
    (x, y)
}

fn intern(name: &str, name_to_id: &mut HashMap<String, usize>) -> usize {
    if let Some(&id) = name_to_id.get(name) {
        id
    } else {
        let id = name_to_id.len();
        name_to_id.insert(name.to_string(), id);
        id
    }
}

#[inline]
fn to_mod(v: i128, p: u128) -> u128 {
    v.rem_euclid(p as i128) as u128
}

#[inline]
fn add_mod(a: u128, b: u128, p: u128) -> u128 {
    let s = a + b;
    if s >= p { s - p } else { s }
}

#[inline]
fn sub_mod(a: u128, b: u128, p: u128) -> u128 {
    if a >= b { a - b } else { a + p - b }
}

fn mod_pow(mut base: u128, mut exp: u128, p: u128) -> u128 {
    let mut res = 1u128;
    base %= p;
    while exp > 0 {
        if exp & 1 == 1 {
            res = (res * base) % p;
        }
        base = (base * base) % p;
        exp >>= 1;
    }
    res
}

fn mod_inv(a: u128, p: u128) -> u128 {
    mod_pow(a, p - 2, p)
}

fn propagate(
    rules: &[Rule],
    var_to_rules: &[Vec<usize>],
    known: &mut [Option<(i128, i128)>],
    queue: &mut VecDeque<usize>,
) {
    while let Some(var) = queue.pop_front() {
        for &rule_idx in &var_to_rules[var] {
            match rules[rule_idx] {
                Rule::Offset { dst, src, dx, dy } => {
                    if let (Some((sx, sy)), None) = (known[src], known[dst]) {
                        known[dst] = Some((sx + dx, sy + dy));
                        queue.push_back(dst);
                    } else if let (Some((tx, ty)), None) = (known[dst], known[src]) {
                        known[src] = Some((tx - dx, ty - dy));
                        queue.push_back(src);
                    }
                }
                Rule::Midpoint { mid, a, b } => {
                    if let (Some((ax, ay)), Some((bx, by)), None) = (known[a], known[b], known[mid])
                    {
                        if (ax + bx) % 2 == 0 && (ay + by) % 2 == 0 {
                            known[mid] = Some(((ax + bx) / 2, (ay + by) / 2));
                            queue.push_back(mid);
                        }
                    } else if let (Some((mx, my)), Some((ax, ay)), None) =
                        (known[mid], known[a], known[b])
                    {
                        known[b] = Some((2 * mx - ax, 2 * my - ay));
                        queue.push_back(b);
                    } else if let (Some((mx, my)), Some((bx, by)), None) =
                        (known[mid], known[b], known[a])
                    {
                        known[a] = Some((2 * mx - bx, 2 * my - by));
                        queue.push_back(a);
                    }
                }
            }
        }
    }
}

// Gaussian elimination over GF(p) for a stupid shovel. Look what you made me do AoC
fn rref_mod(
    comp_vars: &[usize],
    comp_rules: &[usize],
    rules: &[Rule],
    known: &[Option<(i128, i128)>],
    local_idx: &HashMap<usize, usize>,
    p: u128,
) -> HashMap<usize, (u128, u128)> {
    let k = comp_vars.len();
    let m = comp_rules.len();
    let cols = k + 2;
    let mut mat = vec![vec![0u128; cols]; m];

    for (row_i, &r_idx) in comp_rules.iter().enumerate() {
        let row = &mut mat[row_i];
        match rules[r_idx] {
            Rule::Offset { dst, src, dx, dy } => {
                row[k] = to_mod(dx, p);
                row[k + 1] = to_mod(dy, p);
                for (var, coeff) in [(dst, 1i128), (src, -1i128)] {
                    if let Some((x, y)) = known[var] {
                        row[k] = sub_mod(row[k], to_mod(coeff * x, p), p);
                        row[k + 1] = sub_mod(row[k + 1], to_mod(coeff * y, p), p);
                    } else {
                        let c = local_idx[&var];
                        row[c] = add_mod(row[c], to_mod(coeff, p), p);
                    }
                }
            }
            Rule::Midpoint { mid, a, b } => {
                for (var, coeff) in [(mid, 2i128), (a, -1i128), (b, -1i128)] {
                    if let Some((x, y)) = known[var] {
                        row[k] = sub_mod(row[k], to_mod(coeff * x, p), p);
                        row[k + 1] = sub_mod(row[k + 1], to_mod(coeff * y, p), p);
                    } else {
                        let c = local_idx[&var];
                        row[c] = add_mod(row[c], to_mod(coeff, p), p);
                    }
                }
            }
        }
    }

    let mut pivot_row = 0usize;
    let mut pivot_col = vec![None; m];

    for col in 0..k {
        let Some(best) = (pivot_row..m).find(|&r| mat[r][col] != 0) else {
            continue;
        };
        mat.swap(pivot_row, best);

        let inv = mod_inv(mat[pivot_row][col], p);
        if inv != 1 {
            for c in col..cols {
                let v = mat[pivot_row][c];
                if v != 0 {
                    mat[pivot_row][c] = (v * inv) % p;
                }
            }
        }

        let (before, rest) = mat.split_at_mut(pivot_row);
        let (piv, after) = rest.split_first_mut().unwrap();
        for row in before.iter_mut().chain(after.iter_mut()) {
            let factor = row[col];
            if factor == 0 {
                continue;
            }
            row[col] = 0;
            for c in (col + 1)..cols {
                let pv = piv[c];
                if pv != 0 {
                    let sub = (factor * pv) % p;
                    row[c] = sub_mod(row[c], sub, p);
                }
            }
        }

        pivot_col[pivot_row] = Some(col);
        pivot_row += 1;
        if pivot_row == m {
            break;
        }
    }

    let mut determined = HashMap::new();
    for r in 0..pivot_row {
        if let Some(col) = pivot_col[r] {
            if mat[r][(col + 1)..k].iter().all(|&v| v == 0) {
                determined.insert(col, (mat[r][k], mat[r][k + 1]));
            }
        }
    }
    determined
}

fn solve_coupled_components(
    rules: &[Rule],
    var_to_rules: &[Vec<usize>],
    known: &mut [Option<(i128, i128)>],
    protected: &HashSet<usize>,
) -> Vec<usize> {
    let num_vars = known.len();

    // Peeling useless degree-1 nodes like onions so the matrix doesn't cry
    let mut active_rule = vec![true; rules.len()];
    let mut active_var: Vec<bool> = known.iter().map(Option::is_none).collect();
    let mut deg = vec![0usize; num_vars];
    for (r_idx, &rule) in rules.iter().enumerate() {
        let mut touched = [usize::MAX; 3];
        let count = match rule {
            Rule::Offset { dst, src, .. } => {
                touched[0] = dst;
                if src != dst {
                    touched[1] = src;
                    2
                } else {
                    1
                }
            }
            Rule::Midpoint { mid, a, b } => {
                touched[0] = mid;
                let mut n = 1;
                if a != mid {
                    touched[n] = a;
                    n += 1;
                }
                if b != mid && b != a {
                    touched[n] = b;
                    n += 1;
                }
                n
            }
        };
        let mut any_unknown = false;
        for &v in &touched[..count] {
            if active_var[v] {
                deg[v] += 1;
                any_unknown = true;
            }
        }
        if !any_unknown {
            active_rule[r_idx] = false;
        }
    }

    let mut peel_q: VecDeque<usize> = (0..num_vars)
        .filter(|&v| active_var[v] && deg[v] == 1 && !protected.contains(&v))
        .collect();

    while let Some(v) = peel_q.pop_front() {
        if !active_var[v] || deg[v] != 1 {
            continue;
        }
        let Some(&r_idx) = var_to_rules[v].iter().find(|&&r| active_rule[r]) else {
            continue;
        };
        active_var[v] = false;
        active_rule[r_idx] = false;
        let rule_vars: Vec<usize> = match rules[r_idx] {
            Rule::Offset { dst, src, .. } => vec![dst, src],
            Rule::Midpoint { mid, a, b } => vec![mid, a, b],
        };
        let mut seen = HashSet::new();
        for u in rule_vars {
            if seen.insert(u) && active_var[u] {
                deg[u] -= 1;
                if deg[u] == 1 && !protected.contains(&u) {
                    peel_q.push_back(u);
                }
            }
        }
    }

    let mut seen_var = vec![false; num_vars];
    let mut newly_solved = Vec::new();

    for start in 0..num_vars {
        if !active_var[start] || seen_var[start] {
            continue;
        }

        let mut comp_vars = Vec::new();
        let mut comp_rules_set = HashSet::new();
        let mut q = VecDeque::new();
        seen_var[start] = true;
        q.push_back(start);

        while let Some(v) = q.pop_front() {
            comp_vars.push(v);
            for &r_idx in &var_to_rules[v] {
                if !active_rule[r_idx] {
                    continue;
                }
                if comp_rules_set.insert(r_idx) {
                    let rule_vars: [usize; 3] = match rules[r_idx] {
                        Rule::Offset { dst, src, .. } => [dst, src, src],
                        Rule::Midpoint { mid, a, b } => [mid, a, b],
                    };
                    for rv in rule_vars {
                        if active_var[rv] && !seen_var[rv] {
                            seen_var[rv] = true;
                            q.push_back(rv);
                        }
                    }
                }
            }
        }

        if comp_rules_set.is_empty() {
            continue;
        }

        let comp_rules: Vec<usize> = comp_rules_set.into_iter().collect();
        let local_idx: HashMap<usize, usize> = comp_vars
            .iter()
            .enumerate()
            .map(|(i, &v)| (v, i))
            .collect();

        let sol1 = rref_mod(&comp_vars, &comp_rules, rules, known, &local_idx, P1);
        if sol1.is_empty() {
            continue;
        }
        let sol2 = rref_mod(&comp_vars, &comp_rules, rules, known, &local_idx, P2);

        for (local_col, (rx1, ry1)) in sol1 {
            let Some(&(rx2, ry2)) = sol2.get(&local_col) else {
                continue;
            };
            let sx = if rx1 <= P1 / 2 {
                rx1 as i128
            } else {
                rx1 as i128 - P1 as i128
            };
            let sy = if ry1 <= P1 / 2 {
                ry1 as i128
            } else {
                ry1 as i128 - P1 as i128
            };

            // Double-checking with prime #2 because paranoia is free xD
            if to_mod(sx, P2) == rx2 && to_mod(sy, P2) == ry2 {
                let var = comp_vars[local_col];
                known[var] = Some((sx, sy));
                newly_solved.push(var);
            }
        }
    }

    newly_solved
}

fn solve_locations(input: &str) -> HashMap<String, (i128, i128)> {
    let mut name_to_id: HashMap<String, usize> = HashMap::new();
    let mut initial: Vec<(usize, (i128, i128))> = Vec::new();
    let mut rules: Vec<Rule> = Vec::new();

    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        match tokens.as_slice() {
            [name, "is", "at", coords] => {
                let id = intern(name, &mut name_to_id);
                initial.push((id, parse_pair(coords)));
            }
            [dst_name, "is", delta, "from", src_name] => {
                let dst = intern(dst_name, &mut name_to_id);
                let src = intern(src_name, &mut name_to_id);
                let (dx, dy) = parse_pair(delta);
                rules.push(Rule::Offset { dst, src, dx, dy });
            }
            [mid_name, "is", "between", a_name, "and", b_name] => {
                let mid = intern(mid_name, &mut name_to_id);
                let a = intern(a_name, &mut name_to_id);
                let b = intern(b_name, &mut name_to_id);
                rules.push(Rule::Midpoint { mid, a, b });
            }
            _ => panic!("unrecognized instruction: {line:?}"),
        }
    }

    let num_vars = name_to_id.len();
    let mut var_to_rules: Vec<Vec<usize>> = vec![Vec::new(); num_vars];
    for (rule_idx, &rule) in rules.iter().enumerate() {
        match rule {
            Rule::Offset { dst, src, .. } => {
                var_to_rules[dst].push(rule_idx);
                var_to_rules[src].push(rule_idx);
            }
            Rule::Midpoint { mid, a, b } => {
                var_to_rules[mid].push(rule_idx);
                var_to_rules[a].push(rule_idx);
                var_to_rules[b].push(rule_idx);
            }
        }
    }

    let mut known: Vec<Option<(i128, i128)>> = vec![None; num_vars];
    let mut queue: VecDeque<usize> = VecDeque::new();

    for (id, pos) in initial {
        if known[id].is_none() {
            known[id] = Some(pos);
            queue.push_back(id);
        }
    }

    propagate(&rules, &var_to_rules, &mut known, &mut queue);

    let mut protected = HashSet::new();
    for target in ["SHOVEL", "X"] {
        if let Some(&id) = name_to_id.get(target) {
            protected.insert(id);
        }
    }

    let solved_coupled = solve_coupled_components(&rules, &var_to_rules, &mut known, &protected);
    if !solved_coupled.is_empty() {
        queue.extend(solved_coupled);
        propagate(&rules, &var_to_rules, &mut known, &mut queue);
    }

    name_to_id
        .into_iter()
        .filter_map(|(name, id)| known[id].map(|pos| (name, pos)))
        .collect()
}

fn format_target(locations: &HashMap<String, (i128, i128)>, name: &str) -> String {
    let &(x, y) = locations
        .get(name)
        .unwrap_or_else(|| panic!("could not determine coordinates of {name}"));
    format!("{x},{y}")
}

#[cfg(test)]
fn part1(input: &str) -> String {
    let locations = solve_locations(input);
    format_target(&locations, "SHOVEL")
}

#[cfg(test)]
fn part2(input: &str) -> String {
    let locations = solve_locations(input);
    format_target(&locations, "X")
}

fn read_input() -> io::Result<String> {
    if let Some(path) = env::args().nth(1) {
        return fs::read_to_string(path);
    }

    let default_path = "inputs/day07.txt";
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
        eprintln!("No input provided. Save your input to inputs/day07.txt, pass a path as an argument, or pipe via stdin.");
        std::process::exit(1);
    }

    let locations = solve_locations(&input);
    println!("Part 1: {}", format_target(&locations, "SHOVEL"));
    println!("Part 2: {}", format_target(&locations, "X"));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    #[test]
    fn test_part1_example() {
        assert_eq!(part1(EXAMPLE), "10185,13797");
    }

    #[test]
    fn test_coupled_with_free_variables() {
        let input = "\
A is at 0,0
D is at 30,60
B is between A and C
C is between B and D
X is +5,-5 from C
Z is between X and W
";
        assert_eq!(part2(input), "25,35");
    }

    #[test]
    fn test_deep_between_chain() {
        // 100-node midpoint chain. f64 would literally explode here lmao
        let mut lines = vec![
            "V0 is at 0,0".to_string(),
            "V100 is at 1000,-2000".to_string(),
        ];
        for i in 1..100 {
            let name = if i == 50 {
                "X".to_string()
            } else {
                format!("V{i}")
            };
            let prev = if i - 1 == 50 {
                "X".to_string()
            } else {
                format!("V{}", i - 1)
            };
            let next = if i + 1 == 50 {
                "X".to_string()
            } else {
                format!("V{}", i + 1)
            };
            lines.push(format!("{name} is between {prev} and {next}"));
        }
        let input = lines.join("\n");
        assert_eq!(part2(&input), "500,-1000");
    }

    #[test]
    fn test_non_integer_intermediate() {
        // Half-integer intermediate coordinates? Nice try, elf prankster
        let input = "\
A is at 0,0
B is at 1,3
M is between A and B
N is +1,+1 from M
X is between M and N
";
        assert_eq!(part2(input), "1,2");
    }
}
