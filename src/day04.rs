//! Day 4: Printing Department
//!
//! A grid of paper rolls (@) and empty cells. A roll is accessible while
//! fewer than four of its eight neighbors are rolls. Part 1 counts the
//! initially accessible rolls. Part 2 removes all accessible rolls,
//! repeatedly, until nothing is accessible — the removed set is the
//! complement of the 4-core, which is unique, so a single queue-based
//! peeling pass is correct.

pub static INPUT: &str = include_str!("../inputs/04.txt");

struct Grid {
    w: usize,
    h: usize,
    /// true where a roll of paper is present
    rolls: Vec<bool>,
    /// current number of roll-neighbors per cell
    counts: Vec<u8>,
}

fn parse_grid(input: &str) -> Result<Grid, String> {
    let lines: Vec<&str> = input.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    if lines.is_empty() {
        return Err("empty grid".into());
    }
    let w = lines[0].len();
    if lines.iter().any(|l| l.len() != w) {
        return Err("ragged grid".into());
    }
    let h = lines.len();
    let rolls: Vec<bool> = lines
        .iter()
        .flat_map(|l| l.bytes().map(|b| b == b'@'))
        .collect();
    let mut counts = vec![0u8; h * w];
    for y in 0..h {
        for x in 0..w {
            let mut c = 0u8;
            for dy in -1i64..=1 {
                for dx in -1i64..=1 {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let nx = x as i64 + dx;
                    let ny = y as i64 + dy;
                    if (0..w as i64).contains(&nx) && (0..h as i64).contains(&ny) {
                        c += rolls[ny as usize * w + nx as usize] as u8;
                    }
                }
            }
            counts[y * w + x] = c;
        }
    }
    Ok(Grid { w, h, rolls, counts })
}

pub fn part1(input: &str) -> Result<u64, String> {
    let g = parse_grid(input)?;
    Ok(g.counts
        .iter()
        .zip(g.rolls.iter())
        .filter(|(c, r)| **r && **c < 4)
        .count() as u64)
}

/// Peeling: repeatedly remove rolls with fewer than four roll-neighbors.
pub fn part2(input: &str) -> Result<u64, String> {
    let g = parse_grid(input)?;
    let Grid { w, h, mut rolls, mut counts } = g;
    let mut queue: Vec<usize> = (0..rolls.len())
        .filter(|&i| rolls[i] && counts[i] < 4)
        .collect();
    let mut removed = 0u64;
    let mut head = 0usize;
    while head < queue.len() {
        let i = queue[head];
        head += 1;
        if !rolls[i] {
            continue; // already removed via another path
        }
        rolls[i] = false;
        removed += 1;
        let y = i / w;
        let x = i % w;
        for dy in -1i64..=1 {
            for dx in -1i64..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let nx = x as i64 + dx;
                let ny = y as i64 + dy;
                if (0..w as i64).contains(&nx) && (0..h as i64).contains(&ny) {
                    let j = ny as usize * w + nx as usize;
                    if rolls[j] {
                        counts[j] -= 1;
                        if counts[j] < 4 {
                            queue.push(j);
                        }
                    }
                }
            }
        }
    }
    Ok(removed)
}

pub fn both(input: &str) -> Result<(u64, u64), String> {
    Ok((part1(input)?, part2(input)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "..@@.@@@@.\n\
                            @@@.@.@.@@\n\
                            @@@@@.@.@@\n\
                            @.@@@@..@.\n\
                            @@.@@@@.@@\n\
                            .@@@@@@@.@\n\
                            .@.@.@.@@@\n\
                            @.@@@.@@@@\n\
                            .@@@@@@@@.\n\
                            @.@.@@@.@.\n";

    #[test]
    fn example_answers() {
        assert_eq!(part1(EXAMPLE), Ok(13));
        assert_eq!(part2(EXAMPLE), Ok(43));
    }

    #[test]
    fn both_vs_parts_real_input() {
        let (a, b) = both(INPUT).unwrap();
        assert_eq!(a, part1(INPUT).unwrap());
        assert_eq!(b, part2(INPUT).unwrap());
        assert!(b >= a); // the 4-core peeling never removes fewer rolls
    }

    #[test]
    fn dense_block_is_stable() {
        // A solid 4x4 block: corner cells have 3 neighbors (removed),
        // edge cells drop from 5 to 4 (stable), interiors have 8.
        let s = "####\n####\n####\n####\n".replace('#', "@");
        assert_eq!(part1(&s), Ok(4));
        assert_eq!(part2(&s), Ok(4));
        // A solid 3x3 block peels completely.
        let s3 = "###\n###\n###\n".replace('#', "@");
        assert_eq!(part2(&s3), Ok(9));
    }

    #[test]
    fn rejects_bad_input() {
        assert!(part1("").is_err());
        assert!(part1("@\n@@\n").is_err());
    }
}
