//! Day 9: Movie Theater
//!
//! Red tiles listed in loop order (consecutive entries are joined by a
//! straight line of green tiles, last wraps to first). Part 1: the
//! largest axis-aligned rectangle with two red tiles as opposite
//! corners; its area counts the corner tiles, so it is
//! `(dx + 1) * (dy + 1)`.
//!
//! Part 2: only red or green tiles may appear in the rectangle. The
//! green tiles are the loop's path plus its interior. The coordinates
//! are too large to rasterize the whole grid, so the interior is tested
//! with a scanline rule: for a column `x`, let `H(x)` be the rows of the
//! horizontal loop edges whose x-range covers `x` with the half-open
//! convention `x1 <= x < x2` (even count for a simple loop). A non-loop
//! cell `(x, y)` is interior iff the number of `H(x)` rows above `y` is
//! odd. The rule changes only when `H(x)` changes, i.e. at the x
//! endpoints of horizontal edges, so the column range splits into a
//! few hundred slabs with precomputed "forbidden" row intervals. A
//! rectangle is valid iff its row range avoids every forbidden interval
//! of every column it spans (loop rows — horizontal edge rows and
//! vertical edge runs — are always allowed).
//!
//! Pairs are tried in decreasing area order; the first valid pair wins.

pub static INPUT: &str = include_str!("../inputs/09.txt");

#[derive(Clone, Copy)]
struct Pt {
    x: i64,
    y: i64,
}

fn parse(input: &str) -> Result<Vec<Pt>, String> {
    let mut out = Vec::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Some((xs, ys)) = line.split_once(',') else {
            return Err(format!("bad tile '{}'", line));
        };
        let x: i64 = xs.trim().parse().map_err(|_| format!("bad tile '{}'", line))?;
        let y: i64 = ys.trim().parse().map_err(|_| format!("bad tile '{}'", line))?;
        out.push(Pt { x, y });
    }
    if out.is_empty() {
        return Err("no tiles in input".into());
    }
    Ok(out)
}

pub fn part1(input: &str) -> Result<u64, String> {
    let pts = parse(input)?;
    let n = pts.len();
    let mut best = 0u64;
    for i in 0..n {
        for j in (i + 1)..n {
            let dx = (pts[i].x - pts[j].x).abs() + 1;
            let dy = (pts[i].y - pts[j].y).abs() + 1;
            best = best.max((dx as u64) * (dy as u64));
        }
    }
    Ok(best)
}

/// Disjoint sorted row intervals (inclusive). Empty vec = no forbidden rows.
type Intervals = Vec<(i64, i64)>;

/// True if `[a, b]` intersects any interval.
#[inline]
fn overlaps(ivs: &Intervals, a: i64, b: i64) -> bool {
    let idx = ivs.partition_point(|iv| iv.1 < a);
    idx < ivs.len() && ivs[idx].0 <= b
}

/// Forbidden rows for a column whose crossing rows are `rows` (even
/// length, sorted): outside the outermost crossings, and between
/// crossings 1/2, 3/4, ... in 1-based numbering. Loop rows themselves
/// (the crossings) are never forbidden.
fn forbidden_from_rows(rows: &[i64]) -> Intervals {
    if rows.is_empty() {
        return vec![(i64::MIN, i64::MAX)];
    }
    let mut out: Intervals = Vec::with_capacity(rows.len() / 2 + 1);
    out.push((i64::MIN, rows[0] - 1));
    let m = rows.len();
    for k in (1..m - 1).step_by(2) {
        out.push((rows[k] + 1, rows[k + 1] - 1));
    }
    out.push((rows[m - 1] + 1, i64::MAX));
    out
}

/// Subtract closed intervals `holes` (allowed rows) from `forbidden`.
fn subtract(forbidden: Intervals, holes: &[(i64, i64)]) -> Intervals {
    let mut out: Intervals = Vec::with_capacity(forbidden.len() + holes.len());
    for (lo, hi) in forbidden {
        let mut cur = lo;
        for &(hlo, hhi) in holes {
            if hhi < cur || hlo > hi {
                continue;
            }
            if hlo > cur {
                out.push((cur, hlo - 1));
            }
            cur = cur.max(hhi) + 1;
        }
        if cur <= hi {
            out.push((cur, hi));
        }
    }
    out
}

fn merge_runs(mut runs: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    runs.sort_unstable();
    let mut out: Vec<(i64, i64)> = Vec::with_capacity(runs.len());
    for (lo, hi) in runs {
        match out.last_mut() {
            Some(last) if lo <= last.1 + 1 => last.1 = last.1.max(hi),
            _ => out.push((lo, hi)),
        }
    }
    out
}

struct Slab {
    xlo: i64,
    xhi: i64,
    forbidden: Intervals,
}

pub fn part2(input: &str) -> Result<u64, String> {
    let pts = parse(input)?;
    let n = pts.len();

    // Horizontal edges (y, x1, x2) and vertical edges (x -> y runs).
    let mut horiz: Vec<(i64, i64, i64)> = Vec::new();
    let mut vert: std::collections::HashMap<i64, Vec<(i64, i64)>> = std::collections::HashMap::new();
    for i in 0..n {
        let a = pts[i];
        let b = pts[(i + 1) % n];
        if a.y == b.y {
            horiz.push((a.y, a.x.min(b.x), a.x.max(b.x)));
        } else {
            vert.entry(a.x)
                .or_default()
                .push((a.y.min(b.y), a.y.max(b.y)));
        }
    }

    // Sweep the horizontal-edge events to build slabs with constant
    // crossing rows. Coverage is the half-open interval [x1, x2).
    let mut events: std::collections::HashMap<i64, Vec<(i64, i32)>> = std::collections::HashMap::new();
    for &(y, x1, x2) in &horiz {
        events.entry(x1).or_default().push((y, 1));
        events.entry(x2).or_default().push((y, -1));
    }
    let mut xs: Vec<i64> = events.keys().copied().collect();
    xs.sort_unstable();

    let xmin = pts.iter().map(|p| p.x).min().unwrap();
    let xmax = pts.iter().map(|p| p.x).max().unwrap();

    let mut slabs: Vec<Slab> = Vec::new();
    // Columns before the first event: no horizontal edge covers them.
    if let Some(&first) = xs.first() {
        if xmin < first {
            slabs.push(Slab {
                xlo: xmin,
                xhi: first - 1,
                forbidden: vec![(i64::MIN, i64::MAX)],
            });
        }
    }
    let mut active: std::collections::HashMap<i64, i32> = std::collections::HashMap::new();
    for (k, &x) in xs.iter().enumerate() {
        for &(y, sgn) in &events[&x] {
            let c = active.entry(y).or_insert(0);
            *c += sgn;
            if *c == 0 {
                active.remove(&y);
            }
        }
        let mut rows: Vec<i64> = active.keys().copied().collect();
        rows.sort_unstable();
        // The last event's slab runs to xmax; its active set is empty
        // (all edges removed), which correctly marks those columns void.
        let xhi = if k + 1 < xs.len() { xs[k + 1] - 1 } else { xmax };
        slabs.push(Slab {
            xlo: x,
            xhi,
            forbidden: forbidden_from_rows(&rows),
        });
    }

    // Edge columns (vertical edges) and their per-column forbidden rows:
    // the slab's forbidden rows minus the vertical run rows (loop cells).
    let mut edge_cols: Vec<i64> = vert.keys().copied().collect();
    edge_cols.sort_unstable();
    let mut col_forbidden: std::collections::HashMap<i64, Intervals> = std::collections::HashMap::new();
    for &c in &edge_cols {
        let slab = slabs
            .iter()
            .find(|s| s.xlo <= c && c <= s.xhi)
            .expect("edge column within slab range");
        let runs = merge_runs(vert[&c].clone());
        col_forbidden.insert(c, subtract(slab.forbidden.clone(), &runs));
    }

    // All rectangles (two red tiles as opposite corners), sorted by
    // decreasing area; the first valid one is the answer. The sort keys
    // are 16-byte (area, index) pairs — the 32-byte rectangle records
    // themselves are only ever written once, never moved by the sort.
    let mut rects: Vec<(i64, i64, i64, i64)> = Vec::with_capacity(n * (n - 1) / 2);
    let mut order: Vec<(u64, u32)> = Vec::with_capacity(n * (n - 1) / 2);
    for i in 0..n {
        for j in (i + 1)..n {
            let xlo = pts[i].x.min(pts[j].x);
            let xhi = pts[i].x.max(pts[j].x);
            let a = pts[i].y.min(pts[j].y);
            let b = pts[i].y.max(pts[j].y);
            let area = ((xhi - xlo + 1) * (b - a + 1)) as u64;
            rects.push((xlo, xhi, a, b));
            order.push((area, rects.len() as u32 - 1));
        }
    }
    // Ties (equal area) may come out in any order: they return the
    // same answer value.
    order.sort_unstable_by(|p, q| q.0.cmp(&p.0));

    let valid = |xlo: i64, xhi: i64, a: i64, b: i64| -> bool {
        let start = slabs.partition_point(|s| s.xhi < xlo);
        for s in &slabs[start..] {
            if s.xlo > xhi {
                break;
            }
            let c0 = xlo.max(s.xlo);
            let c1 = xhi.min(s.xhi);
            let width = c1 - c0 + 1;
            let e0 = edge_cols.partition_point(|&c| c < c0);
            let e1 = edge_cols.partition_point(|&c| c <= c1);
            if ((e1 - e0) as i64) < width {
                // Non-edge columns present: they see the slab's rows only.
                if overlaps(&s.forbidden, a, b) {
                    return false;
                }
            } else {
                // Every column is an edge column: use its own forbidden set.
                for &c in &edge_cols[e0..e1] {
                    let ivs = &col_forbidden[&c];
                    if overlaps(ivs, a, b) {
                        return false;
                    }
                }
            }
        }
        true
    };

    for &(area, idx) in &order {
        let (xlo, xhi, a, b) = rects[idx as usize];
        if valid(xlo, xhi, a, b) {
            return Ok(area);
        }
    }
    Ok(0)
}

pub fn both(input: &str) -> Result<(u64, u64), String> {
    Ok((part1(input)?, part2(input)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7,1\n11,1\n11,7\n9,7\n9,5\n2,5\n2,3\n7,3\n";

    #[test]
    fn example_answers() {
        assert_eq!(part1(EXAMPLE), Ok(50));
        assert_eq!(part2(EXAMPLE), Ok(24));
    }

    #[test]
    fn both_vs_parts_real_input() {
        let (a, b) = both(INPUT).unwrap();
        assert_eq!(a, part1(INPUT).unwrap());
        assert_eq!(b, part2(INPUT).unwrap());
    }

    #[test]
    fn single_cell_loop() {
        // A 3x3 ring of red tiles; the only rectangle made of red/green
        // tiles with two red opposite corners is the whole 3x3.
        let s = "0,0\n1,0\n2,0\n2,1\n2,2\n1,2\n0,2\n0,1\n";
        assert_eq!(part1(s), Ok(9));
        assert_eq!(part2(s), Ok(9));
    }

    #[test]
    fn empty_rectangle_needs_interior() {
        // Two red tiles not forming a loop with interior: a 2x2 block
        // (list order around the block). The block cells are all loop
        // cells, so the 2x2 rectangle is valid.
        let s = "0,0\n1,0\n1,1\n0,1\n";
        assert_eq!(part1(s), Ok(4));
        assert_eq!(part2(s), Ok(4));
    }

    #[test]
    fn rejects_bad_input() {
        assert!(part1("").is_err());
        assert!(part1("abc\n").is_err());
        assert!(part1("1\n").is_err());
    }
}
