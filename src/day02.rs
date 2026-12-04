//! Day 2: Gift Shop
//!
//! One line of inclusive ID ranges `a-b, a-b, ...`. An ID is invalid when
//! its decimal representation is a repetition of some digit block:
//! part 1 exactly twice (123123, 1188511885), part 2 at least twice
//! (123123123). The ranges can span huge ID values, so instead of
//! scanning every ID we generate candidates: an invalid ID of length L is
//! `w * R` where R = 1 + 10^m + 10^(2m) + ... for some factorization
//! L = k*m (k >= 2) and m-digit `w`; for each range we bound `w` and
//! deduplicate (a string like 111111 is 111^2 = 11^3).

pub static INPUT: &str = include_str!("../inputs/02.txt");

const POW10: [u64; 20] = [
    1, 10, 100, 1_000, 10_000, 100_000, 1_000_000, 10_000_000, 100_000_000, 1_000_000_000,
    10_000_000_000, 100_000_000_000, 1_000_000_000_000, 10_000_000_000_000, 100_000_000_000_000,
    1_000_000_000_000_000, 10_000_000_000_000_000, 100_000_000_000_000_000,
    1_000_000_000_000_000_000, 10_000_000_000_000_000_000,
];

/// Sum of w * R for integer w in [lo, hi] (empty if lo > hi).
#[inline]
fn arith_sum(lo: u64, hi: u64, r: u64) -> u128 {
    if lo > hi {
        return 0;
    }
    let n = hi - lo + 1;
    (n as u128 * (lo + hi) as u128 / 2) * r as u128
}

/// Part 1 candidates in [a, b]: exactly two copies of an m-digit block.
#[inline]
fn exact_twice(a: u64, b: u64) -> u128 {
    let mut total = 0u128;
    for m in 1..=9 {
        let lo_pow = POW10[m - 1]; // smallest m-digit w
        let hi_pow = POW10[m] - 1; // largest m-digit w
        let r = POW10[m] + 1;
        // x = w * r must be in [a, b] and have exactly 2m digits
        // (true automatically when w has m digits).
        let lo = lo_pow.max((a + r - 1) / r);
        let hi = hi_pow.min(b / r);
        total += arith_sum(lo, hi, r);
    }
    total
}

/// Part 2 candidates in [a, b]: w repeated k >= 2 times (k*m digits),
/// deduplicated because a string can have several such representations.
fn repeated_at_least_twice(a: u64, b: u64) -> u128 {
    let mut seen: Vec<u64> = Vec::new();
    for l in 2..=19usize {
        for m in 1..=l / 2 {
            if l % m != 0 {
                continue;
            }
            let k = l / m;
            // R = 1 + 10^m + 10^(2m) + ... + 10^((k-1)m)
            let mut r = 0u128;
            let mut p = 1u128;
            for _ in 0..k {
                r += p;
                p *= POW10[m] as u128;
            }
            let r = r as u64;
            let lo = POW10[m - 1].max((a + r - 1) / r);
            let hi = POW10[m].saturating_sub(1).min(b / r);
            for w in lo..=hi {
                let x = w * r;
                if x >= a && x <= b {
                    seen.push(x);
                }
            }
        }
    }
    seen.sort_unstable();
    seen.dedup();
    seen.iter().map(|&x| x as u128).sum()
}

fn parse_ranges(input: &str) -> Result<Vec<(u64, u64)>, String> {
    let mut out = Vec::new();
    for part in input.trim().split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let Some((lo, hi)) = part.split_once('-') else {
            return Err(format!("bad range '{}'", part));
        };
        let a: u64 = lo.trim().parse().map_err(|_| format!("bad range '{}'", part))?;
        let b: u64 = hi.trim().parse().map_err(|_| format!("bad range '{}'", part))?;
        if a > b {
            return Err(format!("inverted range '{}'", part));
        }
        out.push((a, b));
    }
    if out.is_empty() {
        return Err("no ranges in input".into());
    }
    Ok(out)
}

pub fn part1(input: &str) -> Result<u64, String> {
    let ranges = parse_ranges(input)?;
    Ok(ranges
        .iter()
        .map(|&(a, b)| exact_twice(a, b))
        .sum::<u128>() as u64)
}

pub fn part2(input: &str) -> Result<u64, String> {
    let ranges = parse_ranges(input)?;
    Ok(ranges
        .iter()
        .map(|&(a, b)| repeated_at_least_twice(a, b))
        .sum::<u128>() as u64)
}

pub fn both(input: &str) -> Result<(u64, u64), String> {
    Ok((part1(input)?, part2(input)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,\
                          1698522-1698528,446443-446449,38593856-38593862,565653-565659,\
                          824824821-824824827,2121212118-2121212124";

    #[test]
    fn example_answers() {
        assert_eq!(part1(EXAMPLE), Ok(1_227_775_554));
        assert_eq!(part2(EXAMPLE), Ok(4_174_379_265));
    }

    #[test]
    fn both_vs_parts_real_input() {
        let (a, b) = both(INPUT).unwrap();
        assert_eq!(a, part1(INPUT).unwrap());
        assert_eq!(b, part2(INPUT).unwrap());
    }

    #[test]
    fn dedup_across_representations() {
        // 111111 = 111^2 = 11^3: both representations must yield a
        // single part-2 hit, and it is also exactly-twice (111^2).
        assert_eq!(repeated_at_least_twice(111_111, 111_111), 111_111u128);
        assert_eq!(exact_twice(111_111, 111_111), 111_111u128);
        // 121212 = 12^3 only: one part-2 hit, none for part 1.
        assert_eq!(repeated_at_least_twice(121_212, 121_212), 121_212u128);
        assert_eq!(exact_twice(121_212, 121_212), 0u128);
    }

    #[test]
    fn rejects_bad_input() {
        assert!(part1("").is_err());
        assert!(part1("12-").is_err());
        assert!(part1("5-3").is_err());
        assert!(part1("x-y").is_err());
    }
}
