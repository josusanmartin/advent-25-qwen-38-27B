//! Day 1: Secret Entrance
//!
//! A dial numbered 0-99 (starting at 50) follows a list of rotations
//! (`L<n>` toward lower numbers, `R<n>` toward higher numbers, mod 100).
//! Part 1 counts rotations that *end* at 0; part 2 counts every click
//! that points at 0 (during or at the end of a rotation).

pub static INPUT: &str = include_str!("../inputs/01.txt");

#[inline]
fn move_pos(pos: u32, dir: u8, dist: u32) -> u32 {
    // pos and d are both < 100, so the intermediate value never overflows.
    let d = dist % 100;
    if dir == 0 {
        (pos + d) % 100
    } else {
        (pos + 100 - d) % 100
    }
}

#[inline]
fn parse_rotation(line: &str) -> Result<(u8, u32), String> {
    let bytes = line.as_bytes();
    let (dir, rest) = match bytes.first() {
        Some(&b'R') => (0u8, &bytes[1..]),
        Some(&b'L') => (1u8, &bytes[1..]),
        Some(&c) => return Err(format!("bad rotation direction '{}'", c as char)),
        None => return Err("empty rotation".into()),
    };
    // distance is the run of digits (trailing whitespace ignored)
    let ndigits = rest
        .iter()
        .take_while(|&&c| c.is_ascii_digit())
        .count();
    if ndigits == 0 {
        return Err(format!("bad rotation distance in '{}'", line));
    }
    let dist: u32 = rest[..ndigits]
        .iter()
        .map(|&c| (c - b'0') as u32)
        .fold(0, |acc, d| acc * 10 + d);
    Ok((dir, dist))
}

/// Number of times the rotation *ends* at 0.
pub fn part1(input: &str) -> Result<u64, String> {
    let mut pos: u32 = 50;
    let mut count = 0u64;
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (dir, dist) = parse_rotation(line)?;
        pos = move_pos(pos, dir, dist);
        count += (pos == 0) as u64;
    }
    Ok(count)
}

/// Number of clicks that point at 0, during or at the end of rotations.
pub fn part2(input: &str) -> Result<u64, String> {
    let mut pos: u32 = 50;
    let mut count = 0u64;
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (dir, dist) = parse_rotation(line)?;
        // First click distance that lands on 0, moving in `dir`.
        let first = if dir == 0 {
            if pos == 0 { 100 } else { 100 - pos }
        } else {
            if pos == 0 { 100 } else { pos }
        };
        if (dist as u64) >= (first as u64) {
            count += (dist as u64 - first as u64) / 100 + 1;
        }
        pos = move_pos(pos, dir, dist);
    }
    Ok(count)
}

pub fn both(input: &str) -> Result<(u64, u64), String> {
    Ok((part1(input)?, part2(input)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "L68\nL30\nR48\nL5\nR60\nL55\nL1\nL99\nR14\nL82\n";

    #[test]
    fn example_answers() {
        assert_eq!(part1(EXAMPLE), Ok(3));
        assert_eq!(part2(EXAMPLE), Ok(6));
    }

    #[test]
    fn real_input_matches_parts() {
        let (a, b) = both(INPUT).unwrap();
        assert_eq!(a, part1(INPUT).unwrap());
        assert_eq!(b, part2(INPUT).unwrap());
    }

    #[test]
    fn wraparound_and_long_rotations() {
        // From the puzzle text: L10 from 5 -> 95, then R5 -> 0
        // (L45 first brings the dial from 50 to 5).
        let s = "L45\nL10\nR5\n";
        assert_eq!(part1(s), Ok(1));
        assert_eq!(part2(s), Ok(2));
        // R1000 from 50 hits 0 ten times (50,150,...,950).
        assert_eq!(part2("R1000\n"), Ok(10));
        // L999 from 50: hits 0 at clicks 50,150,...,950 (ten times), ends at 51.
        assert_eq!(part1("L999\n"), Ok(0));
        assert_eq!(part2("L999\n"), Ok(10));
    }

    #[test]
    fn rejects_bad_input() {
        assert!(part1("X5").is_err());
        assert!(part1("R").is_err());
        assert!(part1("R-5").is_err());
    }
}
