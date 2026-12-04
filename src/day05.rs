//! Day 5: Cafeteria
//!
//! A list of fresh ID ranges, a blank line, then available ingredient
//! IDs. Part 1 counts available IDs that fall in at least one range;
//! part 2 is the total size of the union of the ranges. Both reduce to
//! sorting the ranges and merging them into a disjoint union.

pub static INPUT: &str = include_str!("../inputs/05.txt");

#[derive(Clone, Copy)]
struct Interval {
    lo: u64,
    hi: u64,
}

fn parse(input: &str) -> Result<(Vec<Interval>, Vec<u64>), String> {
    let mut ranges = Vec::new();
    let mut ids = Vec::new();
    let mut seen_blank = false;
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            seen_blank = true;
            continue;
        }
        if !seen_blank {
            let Some((lo, hi)) = line.split_once('-') else {
                return Err(format!("bad range '{}'", line));
            };
            let a: u64 = lo.trim()
                .parse()
                .map_err(|_| format!("bad range '{}'", line))?;
            let b: u64 = hi.trim()
                .parse()
                .map_err(|_| format!("bad range '{}'", line))?;
            if a > b {
                return Err(format!("inverted range '{}'", line));
            }
            ranges.push(Interval { lo: a, hi: b });
        } else {
            let id: u64 = line
                .parse()
                .map_err(|_| format!("bad id '{}'", line))?;
            ids.push(id);
        }
    }
    if ranges.is_empty() {
        return Err("no ranges in input".into());
    }
    Ok((ranges, ids))
}

/// Merge overlapping/adjacent-touching ranges into a disjoint union.
fn merge(ranges: &mut Vec<Interval>) {
    ranges.sort_by_key(|r| r.lo);
    let mut out: Vec<Interval> = Vec::with_capacity(ranges.len());
    for r in ranges.iter() {
        match out.last_mut() {
            Some(last) if r.lo <= last.hi + 1 => {
                last.hi = last.hi.max(r.hi);
            }
            _ => out.push(*r),
        }
    }
    *ranges = out;
}

fn union(ranges: &mut Vec<Interval>) -> Vec<Interval> {
    merge(ranges);
    ranges.to_vec()
}

pub fn part1(input: &str) -> Result<u64, String> {
    let (mut ranges, ids) = parse(input)?;
    let u = union(&mut ranges);
    Ok(ids.iter().filter(|&&id| u.binary_search_by(|r| {
        if id < r.lo {
            std::cmp::Ordering::Greater
        } else if id > r.hi {
            std::cmp::Ordering::Less
        } else {
            std::cmp::Ordering::Equal
        }
    })
    .is_ok())
    .count() as u64)
}

pub fn part2(input: &str) -> Result<u64, String> {
    let (mut ranges, _) = parse(input)?;
    let u = union(&mut ranges);
    Ok(u.iter().map(|r| r.hi - r.lo + 1).sum())
}

pub fn both(input: &str) -> Result<(u64, u64), String> {
    Ok((part1(input)?, part2(input)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "3-5\n10-14\n16-20\n12-18\n\n1\n5\n8\n11\n17\n32\n";

    #[test]
    fn example_answers() {
        assert_eq!(part1(EXAMPLE), Ok(3));
        assert_eq!(part2(EXAMPLE), Ok(14));
    }

    #[test]
    fn both_vs_parts_real_input() {
        let (a, b) = both(INPUT).unwrap();
        assert_eq!(a, part1(INPUT).unwrap());
        assert_eq!(b, part2(INPUT).unwrap());
    }

    #[test]
    fn rejects_bad_input() {
        assert!(part1("").is_err());
        assert!(part1("5-3\n\n1\n").is_err());
        assert!(part1("5-3").is_err());
    }
}
