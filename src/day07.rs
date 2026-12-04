//! Day 7: Laboratories
//!
//! Tachyon beams enter at `S` and move straight down. A splitter (`^`)
//! stops a beam and emits two beams from the cells immediately left and
//! right of the splitter.
//!
//! A beam state is a cell `(y, x)` with the beam moving down. Its
//! successor states are the two cells beside the next splitter reached
//! in column `x` (or the beam exits). Rows strictly increase along the
//! graph, so it is a DAG:
//!
//! - Part 1 = number of distinct splitter states reached (classical
//!   beams merge, so each state is counted once).
//! - Part 2 = number of distinct journeys (timeline = full path from S
//!   to an exit), computed with DP over the DAG; paths that meet at the
//!   same cell stay distinct.

pub static INPUT: &str = include_str!("../inputs/07.txt");

struct Manifold {
    w: usize,
    h: usize,
    cells: Vec<u8>, // b'.', b'^', b'S'
    start: (usize, usize),
    /// next splitter row strictly below y in column x, or None
    /// (computed per column for O(1) beam travel)
    next_split: Vec<Vec<Option<usize>>>,
}

fn parse(input: &str) -> Result<Manifold, String> {
    let lines: Vec<&str> = input.lines().map(str::trim_end).collect();
    if lines.is_empty() {
        return Err("empty manifold".into());
    }
    let w = lines[0].len();
    if lines.iter().any(|l| l.len() != w) {
        return Err("ragged manifold".into());
    }
    let h = lines.len();
    let mut cells = vec![b'.'; h * w];
    let mut start = None;
    for y in 0..h {
        for x in 0..w {
            let c = lines[y].as_bytes()[x];
            match c {
                b'.' | b'^' => cells[y * w + x] = c,
                b'S' => {
                    if start.is_some() {
                        return Err("two S markers".into());
                    }
                    cells[y * w + x] = b'S';
                    start = Some((y, x));
                }
                c => return Err(format!("bad cell '{}'", c as char)),
            }
        }
    }
    let start = start.ok_or("no S marker")?;

    // For each column, next_split[y][x] = smallest splitter row > y.
    let mut next_split = vec![Vec::new(); w];
    for x in 0..w {
        let mut ns = vec![None; h];
        let mut next_below: Option<usize> = None;
        for y in (0..h).rev() {
            ns[y] = next_below;
            if cells[y * w + x] == b'^' {
                next_below = Some(y);
            }
        }
        next_split[x] = ns;
    }

    Ok(Manifold { w, h, cells, start, next_split })
}

/// One beam state: the beam is in cell (y, x), moving down.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct State {
    y: usize,
    x: usize,
}

/// Follow a beam from (y, x) downward: returns the next splitter hit
/// or None if the beam exits the bottom.
#[inline]
fn beam_travel(m: &Manifold, s: State) -> Option<State> {
    m.next_split[s.x][s.y].map(|sy| State { y: sy, x: s.x })
}

/// Both parts in one pass over the beam-state DAG.
fn solve(m: &Manifold) -> (u64, u128) {
    // Discover all reachable beam states (classical merging: a state is
    // one beam moving down through (y, x)).
    let mut states: Vec<State> = vec![State { y: m.start.0, x: m.start.1 }];
    let mut seen: Vec<bool> = vec![false; m.h * m.w];
    seen[m.start.0 * m.w + m.start.1] = true;
    let mut head = 0;
    while head < states.len() {
        let s = states[head];
        head += 1;
        if let Some(nxt) = beam_travel(m, s) {
            for dx in [-1isize, 1] {
                let nx = s.x as isize + dx;
                if (0..m.w as isize).contains(&nx) {
                    let i = nxt.y * m.w + nx as usize;
                    if !seen[i] {
                        seen[i] = true;
                        states.push(State { y: nxt.y, x: nx as usize });
                    }
                }
            }
        }
    }

    // All edges go to a strictly lower row, so a stable sort by row is
    // topological order.
    states.sort_by_key(|s| s.y);

    // dp[state] = number of distinct journeys (timelines) reaching it.
    let mut dp = vec![0u128; m.h * m.w];
    dp[m.start.0 * m.w + m.start.1] = 1;
    let mut hit: Vec<bool> = vec![false; m.h * m.w]; // splitter cells reached
    let mut splits = 0u64;
    let mut timelines = 0u128;

    for &s in &states {
        let v = dp[s.y * m.w + s.x];
        if v == 0 {
            continue;
        }
        match beam_travel(m, s) {
            Some(nxt) => {
                // Two beam states in one column can both reach the same
                // splitter; physically that is one split.
                let si = nxt.y * m.w + s.x;
                if !hit[si] {
                    hit[si] = true;
                    splits += 1;
                }
                for dx in [-1isize, 1] {
                    let nx = s.x as isize + dx;
                    if (0..m.w as isize).contains(&nx) {
                        let i = nxt.y * m.w + nx as usize;
                        dp[i] += v;
                    }
                }
            }
            None => timelines += v,
        }
    }
    (splits, timelines)
}

pub fn part1(input: &str) -> Result<u64, String> {
    Ok(solve(&parse(input)?).0)
}

pub fn part2(input: &str) -> Result<u64, String> {
    Ok(solve(&parse(input)?).1 as u64)
}

pub fn both(input: &str) -> Result<(u64, u64), String> {
    let m = parse(input)?;
    let (a, b) = solve(&m);
    Ok((a, b as u64))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = concat!(
        ".......S.......\n",
        "...............\n",
        ".......^.......\n",
        "...............\n",
        "......^.^......\n",
        "...............\n",
        ".....^.^.^.....\n",
        "...............\n",
        "....^.^...^....\n",
        "...............\n",
        "...^.^...^.^...\n",
        "...............\n",
        "..^...^.....^..\n",
        "...............\n",
        ".^.^.^.^.^...^.\n",
        "...............\n",
    );

    #[test]
    fn example_answers() {
        assert_eq!(part1(EXAMPLE), Ok(21));
        assert_eq!(part2(EXAMPLE), Ok(40));
    }

    #[test]
    fn both_vs_parts_real_input() {
        let (a, b) = both(INPUT).unwrap();
        assert_eq!(a, part1(INPUT).unwrap());
        assert_eq!(b, part2(INPUT).unwrap());
    }

    #[test]
    fn simple_splitter() {
        // S above a single splitter: one split, two timelines (left/right).
        let s = ".S.\n...\n.^.\n...\n";
        let (p1, p2) = both(s).unwrap();
        assert_eq!(p1, 1);
        assert_eq!(p2, 2);
    }

    #[test]
    fn beam_exits_without_splitter() {
        let s = "S\n.\n";
        let (p1, p2) = both(s).unwrap();
        assert_eq!(p1, 0);
        assert_eq!(p2, 1);
    }

    #[test]
    fn rejects_bad_input() {
        assert!(part1("").is_err());
        assert!(part1(".S.\n.S.\n").is_err());
    }
}
