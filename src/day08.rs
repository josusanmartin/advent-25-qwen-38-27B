//! Day 8: Playground
//!
//! Junction boxes in 3D space. Pairs are considered in order of
//! increasing straight-line distance (squared distance; ties broken by
//! index pair). Part 1 connects the `k` closest pairs (a pair whose
//! endpoints are already in the same circuit is still consumed, it just
//! changes nothing) and reports the product of the three largest circuit
//! sizes. Part 2 keeps going down the same ordered list until one
//! circuit remains and reports the product of the X coordinates of the
//! last connection — the final edge of the Kruskal process.
//!
//! The real input has 1000 boxes, so `k = 1000`; the puzzle example has
//! 20 boxes and uses `k = 10`.
//!
//! Pairs are drawn from a min-heap (O(n^2) build, O(1) amortized per
//! pop) instead of a full sort: the search only consumes the ordered
//! prefix it needs — the first `k` pairs plus the run down to the last
//! merge — and the real input completes after ~0.9% of all pairs.

pub static INPUT: &str = include_str!("../inputs/08.txt");

#[derive(Clone, Copy)]
struct Pt {
    x: u64,
    y: u64,
    z: u64,
}

fn parse(input: &str) -> Result<Vec<Pt>, String> {
    let mut out = Vec::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split(',');
        let mut vals = [0u64; 3];
        for i in 0..3 {
            vals[i] = parts
                .next()
                .ok_or_else(|| format!("bad point '{}'", line))?
                .trim()
                .parse()
                .map_err(|_| format!("bad point '{}'", line))?;
        }
        if parts.next().is_some() {
            return Err(format!("too many coordinates in '{}'", line));
        }
        out.push(Pt { x: vals[0], y: vals[1], z: vals[2] });
    }
    if out.is_empty() {
        return Err("no points in input".into());
    }
    Ok(out)
}

fn squared_distance(a: &Pt, b: &Pt) -> u64 {
    let dx = a.x as i64 - b.x as i64;
    let dy = a.y as i64 - b.y as i64;
    let dz = a.z as i64 - b.z as i64;
    (dx * dx + dy * dy + dz * dz) as u64
}

struct DisjointSet {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl DisjointSet {
    fn new(n: usize) -> Self {
        DisjointSet {
            parent: (0..n).collect(),
            size: vec![1; n],
        }
    }

    fn find(&mut self, x: usize) -> usize {
        let mut r = x;
        while self.parent[r] != r {
            r = self.parent[r];
        }
        // path halving
        let mut cur = x;
        while self.parent[cur] != r {
            let next = self.parent[cur];
            self.parent[cur] = r;
            cur = next;
        }
        r
    }

    /// Unites the sets of `a` and `b`; true if a merge actually happened.
    fn union(&mut self, a: usize, b: usize) -> bool {
        let ra = self.find(a);
        let rb = self.find(b);
        if ra == rb {
            return false;
        }
        if self.size[ra] < self.size[rb] {
            return self.union(rb, a);
        }
        self.parent[rb] = ra;
        self.size[ra] += self.size[rb];
        true
    }
}

/// One ordered pair: squared distance first, then the index pair
/// (i, j) as tie-break — the exact total order the puzzle requires.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct P {
    d: u64,
    i: u32,
    j: u32,
}

/// Min-heap over all i < j pairs, built in O(n^2) total (generate +
/// bottom-up heapify, not n log n pushes). Pops come out in the
/// puzzle's pair order; the search consumes only the prefix it needs.
struct PairHeap(Vec<P>);

impl PairHeap {
    fn new(pts: &[Pt]) -> Self {
        let n = pts.len();
        let mut v = Vec::with_capacity(n * (n - 1) / 2);
        for i in 0..n {
            for j in (i + 1)..n {
                v.push(P {
                    d: squared_distance(&pts[i], &pts[j]),
                    i: i as u32,
                    j: j as u32,
                });
            }
        }
        // Bottom-up heapify: amortized O(1) per element.
        let mut i = v.len() / 2;
        while i > 0 {
            i -= 1;
            Self::sift_down(&mut v, i);
        }
        PairHeap(v)
    }

    fn pop(&mut self) -> Option<P> {
        let v = &mut self.0;
        if v.is_empty() {
            return None;
        }
        let top = v[0];
        v[0] = v[v.len() - 1];
        v.pop();
        if !v.is_empty() {
            Self::sift_down(v, 0);
        }
        Some(top)
    }

    fn sift_down(v: &mut [P], mut i: usize) {
        let n = v.len();
        loop {
            let l = 2 * i + 1;
            if l >= n {
                break;
            }
            let r = l + 1;
            let mut m = l;
            if r < n && v[r] < v[l] {
                m = r;
            }
            if v[m] < v[i] {
                v.swap(i, m);
                i = m;
            } else {
                break;
            }
        }
    }
}

/// Connect the `k` closest pairs, then report (product of three largest
/// circuit sizes after those `k` connections, product of X coordinates
/// of the connection that completes one circuit).
fn solve(pts: &[Pt], k: usize) -> (u64, u64) {
    let n = pts.len();
    let mut heap = PairHeap::new(pts);
    let mut dsu = DisjointSet::new(n);

    let take = k.min(n * (n - 1) / 2);
    for _ in 0..take {
        let P { i, j, .. } = heap.pop().expect("pair heap exhausted");
        dsu.union(i as usize, j as usize);
    }

    // Sizes of the three largest circuits (count members per root).
    let mut roots: Vec<usize> = (0..n).map(|i| dsu.find(i)).collect();
    roots.sort_unstable();
    let mut sizes: Vec<usize> = Vec::new();
    let mut run = 1usize;
    for i in 1..roots.len() {
        if roots[i] == roots[i - 1] {
            run += 1;
        } else {
            sizes.push(run);
            run = 1;
        }
    }
    sizes.push(run);
    sizes.sort_unstable_by(|a, b| b.cmp(a));
    let p1 = sizes[0] as u64 * sizes[1] as u64 * sizes[2] as u64;

    // Continue down the ordered list until one circuit remains; the
    // heap hands pairs out in exactly that order, and the real input
    // completes after ~0.9% of them (a full sort would pay for all).
    let mut last: (usize, usize) = (0, 0);
    loop {
        let Some(P { i, j, .. }) = heap.pop() else {
            break;
        };
        if dsu.union(i as usize, j as usize) {
            last = (i as usize, j as usize);
            // n - 1 successful unions total; stop once everything merged.
            let r0 = dsu.find(0);
            if dsu.size[r0] == n {
                break;
            }
        }
    }
    (p1, pts[last.0].x * pts[last.1].x)
}

pub fn part1(input: &str) -> Result<u64, String> {
    let pts = parse(input)?;
    Ok(solve(&pts, 1000).0)
}

pub fn part2(input: &str) -> Result<u64, String> {
    let pts = parse(input)?;
    Ok(solve(&pts, 1000).1)
}

pub fn both(input: &str) -> Result<(u64, u64), String> {
    let pts = parse(input)?;
    Ok(solve(&pts, 1000))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "162,817,812\n\
                          57,618,57\n\
                          906,360,560\n\
                          592,479,940\n\
                          352,342,300\n\
                          466,668,158\n\
                          542,29,236\n\
                          431,825,988\n\
                          739,650,466\n\
                          52,470,668\n\
                          216,146,977\n\
                          819,987,18\n\
                          117,168,530\n\
                          805,96,715\n\
                          346,949,466\n\
                          970,615,88\n\
                          941,993,340\n\
                          862,61,35\n\
                          984,92,344\n\
                          425,690,689\n";

    #[test]
    fn example_answers() {
        // Example has 20 boxes and connects the 10 closest pairs.
        let pts = parse(EXAMPLE).unwrap();
        assert_eq!(pts.len(), 20);
        assert_eq!(solve(&pts, 10).0, 40);
        assert_eq!(solve(&pts, 10).1, 25_272);
    }

    #[test]
    fn both_vs_parts_real_input() {
        let (a, b) = both(INPUT).unwrap();
        assert_eq!(a, part1(INPUT).unwrap());
        assert_eq!(b, part2(INPUT).unwrap());
    }

    #[test]
    fn tiny_case() {
        // Four boxes on a line: x = 0, 1, 3, 10. Pairs by distance:
        // (0,1) d=1, (1,2) d=4, (0,2) d=9, ... k=1 merges {0,1}:
        // sizes 2,1,1 -> product 2. Completing the circuit needs the
        // edge (1,2) or (2,3): Kruskal picks (1,2) first (d=4 < 49),
        // then (2,3): last connection joins box 3 (x=10) -> 3 * 10 = 30.
        let s = "0,0,0\n1,0,0\n3,0,0\n10,0,0\n";
        assert_eq!(solve(&parse(s).unwrap(), 1).0, 2);
        assert_eq!(solve(&parse(s).unwrap(), 1).1, 30);
    }

    #[test]
    fn rejects_bad_input() {
        assert!(parse("").is_err());
        assert!(parse("1,2\n").is_err());
        assert!(parse("1,2,3,4\n").is_err());
    }
}
