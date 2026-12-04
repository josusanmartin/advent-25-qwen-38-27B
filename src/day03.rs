//! Day 3: Lobby
//!
//! Each line is a bank of battery joltage digits (1-9). Part 1: the
//! largest 2-digit number formed by two batteries in order. Part 2: the
//! largest 12-digit number formed by twelve batteries in order. The
//! largest fixed-length subsequence is the classic greedy: at each
//! position pick the largest digit that still leaves enough remaining
//! digits to fill the rest.

pub static INPUT: &str = include_str!("../inputs/03.txt");

/// Largest k-digit subsequence of `d` (digits 1-9, d.len() >= k).
/// Returns the digit positions; caller assembles the value.
fn pick_positions(d: &[u8], k: usize) -> Option<Vec<usize>> {
    let n = d.len();
    if n < k {
        return None;
    }
    let mut out = Vec::with_capacity(k);
    let mut start = 0usize;
    for step in 0..k {
        // must leave k-step-1 digits after the pick
        let window_end = n - (k - step) + 1;
        let mut best = usize::MAX;
        let mut best_val = 0u8;
        // scan [start, window_end) for the largest digit (first occurrence wins)
        for i in start..window_end {
            let v = d[i] - b'0';
            if v > best_val {
                best_val = v;
                best = i;
            }
        }
        out.push(best);
        start = best + 1;
    }
    Some(out)
}

fn largest_subseq_value(d: &[u8], k: usize) -> Option<u64> {
    let pos = pick_positions(d, k)?;
    let mut v = 0u64;
    for &i in &pos {
        v = v * 10 + (d[i] - b'0') as u64;
    }
    Some(v)
}

pub fn part1(input: &str) -> Result<u64, String> {
    let mut total = 0u64;
    for line in input.lines() {
        let line: Vec<u8> = line.bytes().filter(|b| b.is_ascii_digit()).collect();
        if line.len() < 2 {
            continue;
        }
        total += largest_subseq_value(&line, 2).ok_or("bank too short")?;
    }
    Ok(total)
}

pub fn part2(input: &str) -> Result<u64, String> {
    let mut total = 0u128;
    for line in input.lines() {
        let line: Vec<u8> = line.bytes().filter(|b| b.is_ascii_digit()).collect();
        if line.len() < 12 {
            continue;
        }
        total += largest_subseq_value(&line, 12).ok_or("bank too short")? as u128;
    }
    Ok(total as u128 as u64)
}

pub fn both(input: &str) -> Result<(u64, u64), String> {
    Ok((part1(input)?, part2(input)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "987654321111111\n811111111111119\n234234234234278\n818181911112111\n";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), Ok(98 + 89 + 78 + 92));
    }

    #[test]
    fn part2_example() {
        let expected: u128 = 987_654_321_111u128 + 811_111_111_119u128
            + 434_234_234_278u128 + 888_911_112_111u128;
        assert_eq!(part2(EXAMPLE), Ok(expected as u128 as u64));
    }

    #[test]
    fn both_vs_parts_real_input() {
        let (a, b) = both(INPUT).unwrap();
        assert_eq!(a, part1(INPUT).unwrap());
        assert_eq!(b, part2(INPUT).unwrap());
    }

    #[test]
    fn greedy_edges() {
        assert_eq!(largest_subseq_value(b"12345".as_slice(), 2), Some(45));
        // must leave room: 9 at the very end can't be the first pick
        assert_eq!(largest_subseq_value(b"191919191919".as_slice(), 4), Some(9999));
        assert_eq!(largest_subseq_value(b"123", 2), Some(23));
        assert_eq!(largest_subseq_value(b"123", 3), Some(123));
        assert_eq!(largest_subseq_value(b"12", 3), None);
    }
}
