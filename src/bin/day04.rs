use std::env;
use std::fs;
use std::io::{self, Read};

// Ah yes, NTT for a barcode printer. Totally normal Tuesday xD
const MOD: u64 = 998_244_353;
const PRIMITIVE_ROOT: u64 = 3;

fn color_index(b: u8) -> Option<usize> {
    match b {
        b'r' => Some(0),
        b'o' => Some(1),
        b'y' => Some(2),
        b'g' => Some(3),
        b'b' => Some(4),
        b'v' => Some(5),
        b'?' => None,
        other => panic!("unexpected barcode character: {:?}", other as char), // Who invited this guy??
    }
}

#[inline]
fn add_mod(a: u32, b: u32) -> u32 {
    let s = a + b;
    if s >= MOD as u32 { s - MOD as u32 } else { s }
}

#[inline]
fn sub_mod(a: u32, b: u32) -> u32 {
    if a >= b { a - b } else { a + MOD as u32 - b }
}

fn mod_pow(mut base: u64, mut exp: u64) -> u64 {
    let mut result = 1u64;
    base %= MOD;
    while exp > 0 {
        if exp & 1 == 1 {
            result = (result * base) % MOD;
        }
        base = (base * base) % MOD;
        exp >>= 1;
    }
    result
}

fn ntt(a: &mut [u32], invert: bool) {
    let n = a.len();
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            a.swap(i, j);
        }
    }

    let mut len = 2;
    while len <= n {
        let mut wlen = mod_pow(PRIMITIVE_ROOT, (MOD - 1) / len as u64);
        if invert {
            wlen = mod_pow(wlen, MOD - 2);
        }
        let half = len >> 1;
        for chunk in a.chunks_exact_mut(len) {
            let mut w = 1u64;
            for i in 0..half {
                let u = chunk[i] as u64;
                let v = (chunk[i + half] as u64 * w) % MOD;
                let x = if u + v >= MOD { u + v - MOD } else { u + v };
                let y = if u >= v { u - v } else { u + MOD - v };
                chunk[i] = x as u32;
                chunk[i + half] = y as u32;
                w = (w * wlen) % MOD;
            }
        }
        len <<= 1;
    }

    if invert {
        let inv_n = mod_pow(n as u64, MOD - 2);
        for x in a.iter_mut() {
            *x = (*x as u64 * inv_n % MOD) as u32;
        }
    }
}

fn min_instructions_direct(bytes: &[u8]) -> usize {
    let n = bytes.len();
    assert!(n > 0, "barcode must not be empty");

    let mut known: Vec<(usize, usize)> = Vec::new();
    for (i, &b) in bytes.iter().enumerate() {
        if let Some(c) = color_index(b) {
            known.push((i, c));
        }
    }

    if known.len() <= 1 {
        return 1;
    }

    let mut slot = vec![u8::MAX; n];
    for p in 1..n {
        slot[..p].fill(u8::MAX);
        let mut ok = true;
        for &(pos, color) in &known {
            let r = pos % p;
            let current = slot[r];
            let color = color as u8;
            if current == u8::MAX {
                slot[r] = color;
            } else if current != color {
                ok = false;
                break;
            }
        }
        if ok {
            return p;
        }
    }

    n
}

fn min_instructions_ntt(bytes: &[u8]) -> usize {
    let n = bytes.len();
    assert!(n > 0, "barcode must not be empty");

    let mut positions: [Vec<usize>; 6] = std::array::from_fn(|_| Vec::new());
    let mut known_count = 0usize;
    for (i, &b) in bytes.iter().enumerate() {
        if let Some(c) = color_index(b) {
            positions[c].push(i);
            known_count += 1;
        }
    }

    if known_count <= 1 {
        return 1;
    }

    let size = (2 * n - 1).next_power_of_two();
    let mut sum_a = vec![0u32; size];
    let mut sum_ra = vec![0u32; size];
    let mut same = vec![0u32; size];
    let mut fa = vec![0u32; size];
    let mut fra = vec![0u32; size];

    for color_pos in &positions {
        if color_pos.is_empty() {
            continue;
        }
        fa.fill(0);
        fra.fill(0);
        for &pos in color_pos {
            fa[pos] = 1;
            fra[n - 1 - pos] = 1;
        }
        ntt(&mut fa, false);
        ntt(&mut fra, false);
        for k in 0..size {
            sum_a[k] = add_mod(sum_a[k], fa[k]);
            sum_ra[k] = add_mod(sum_ra[k], fra[k]);
            let prod = (fa[k] as u64 * fra[k] as u64 % MOD) as u32;
            same[k] = add_mod(same[k], prod);
        }
    }

    let mut diff = fa;
    for k in 0..size {
        let total = (sum_a[k] as u64 * sum_ra[k] as u64 % MOD) as u32;
        diff[k] = sub_mod(total, same[k]);
    }
    ntt(&mut diff, true);

    for p in 1..n {
        let mut valid = true;
        let mut d = p;
        while d < n {
            if diff[n - 1 + d] != 0 {
                valid = false;
                break;
            }
            d += p;
        }
        if valid {
            return p;
        }
    }

    n
}

fn min_instructions(barcode: &str) -> usize {
    let bytes = barcode.as_bytes();
    if bytes.len() <= 256 {
        min_instructions_direct(bytes) // Baby mode for tiny barcodes
    } else {
        min_instructions_ntt(bytes) // Summoning polynomial black magic HAHAHA
    }
}

fn part1(input: &str) -> u64 {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| min_instructions(line) as u64)
        .sum()
}

// Just ignore the newlines they said, it'll be fun they said
fn part2(input: &str) -> u64 {
    let joined: String = input.chars().filter(|c| !c.is_whitespace()).collect();
    min_instructions(&joined) as u64
}

fn read_input() -> io::Result<String> {
    if let Some(path) = env::args().nth(1) {
        return fs::read_to_string(path);
    }

    let default_path = "inputs/day04.txt";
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
        eprintln!("No input provided. Save your input to inputs/day04.txt, pass a path as an argument, or pipe via stdin.");
        std::process::exit(1);
    }

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

// Time to pray the polynomial gods didn't lie to us
#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_PART1: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

    const EXAMPLE_PART2: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

    #[test]
    fn test_min_instructions_each_example() {
        let cases = [
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ];
        for (barcode, expected) in cases {
            assert_eq!(min_instructions_direct(barcode.as_bytes()), expected);
            assert_eq!(min_instructions_ntt(barcode.as_bytes()), expected);
        }
    }

    #[test]
    fn test_part1_example() {
        assert_eq!(part1(EXAMPLE_PART1), 16);
    }

    #[test]
    fn test_part2_example() {
        let joined: String = EXAMPLE_PART2
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        assert_eq!(min_instructions_direct(joined.as_bytes()), 16);
        assert_eq!(min_instructions_ntt(joined.as_bytes()), 16);
        assert_eq!(part2(EXAMPLE_PART2), 16);
    }

    #[test]
    fn test_ntt_matches_direct_random() {
        let alphabet = *b"roygbv????????";
        let mut seed = 0x1234_5678_9abc_def0u64;
        for len in [1, 2, 5, 17, 64, 150, 300] {
            for _ in 0..10 {
                let mut s = Vec::with_capacity(len);
                for _ in 0..len {
                    seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                    let idx = ((seed >> 33) as usize) % alphabet.len();
                    s.push(alphabet[idx]);
                }
                assert_eq!(
                    min_instructions_direct(&s),
                    min_instructions_ntt(&s),
                    "mismatch for {:?}",
                    std::str::from_utf8(&s).unwrap()
                );
            }
        }
    }
}
