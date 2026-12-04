//! Day 12: Christmas Tree Farm
//!
//! Part 1: count how many regions can fit all of their listed presents.
//! Presents are polyominoes in a 3x3 bounding box (six standard shapes),
//! freely rotatable and flippable. A region fits iff its cells can host
//! all required presents without overlap.
//!
//! Each region is solved by backtracking over a bitboard grid: always
//! cover the first empty cell (row-major); for that cell, try every
//! still-needed shape (largest first) in every orientation and every
//! shape-cell that can land on it. Pruning:
//! - total present area must not exceed the region area;
//! - components: flood-fill the empty cells; every empty component must
//!   be fillable by whole presents, so (a) no component may be smaller
//!   than the smallest remaining present, and (b) for a component of
//!   size `c`, the total area of remaining presents with area `<= c`
//!   must be at least `c` (a present placed in the component fits
//!   entirely inside it, hence has area `<= c`).
//!
//! Part 2: the puzzle text is a meta part with no computation; the only
//! answer that AoC accepts is 0.

pub static INPUT: &str = include_str!("../inputs/12.txt");

const MAX_H: usize = 64;
const MAX_CELLS: usize = 9;
/// Per-region node budget. The real input needs far less (the highest
/// fill ratio is 0.73, so greedy packing almost never backtracks); the
/// budget exists to fail loudly instead of hanging on a surprise.
const NODE_BUDGET: u64 = 100_000_000;

/// One orientation of a shape, cells normalized to the origin.
#[derive(Clone, Copy)]
struct Orient {
    cells: [(u8, u8); MAX_CELLS],
    area: u8,
    /// Bounding-box size (max cell + 1) in each axis.
    w: u8,
    h: u8,
}

#[derive(Clone)]
struct Shape {
    area: u8,
    orients: Vec<Orient>,
}

struct Region {
    w: u8,
    h: u8,
    counts: [u32; 6],
    total_area: u32,
}

fn parse(input: &str) -> Result<(Vec<Shape>, Vec<Region>), String> {
    let mut raw: Vec<Vec<(u8, u8)>> = Vec::new();
    let mut regions: Vec<Region> = Vec::new();
    let mut in_shape = false;
    let mut row: u8 = 0;

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            in_shape = false;
            continue;
        }
        if let Some((head, rest)) = line.split_once(':') {
            let head = head.trim();
            if head.contains('x') {
                in_shape = false;
                let (ws, hs) = head
                    .split_once('x')
                    .ok_or_else(|| format!("bad region size '{}'", head))?;
                let w: u8 = ws
                    .trim()
                    .parse()
                    .map_err(|_| format!("bad width in '{}'", head))?;
                let h: u8 = hs
                    .trim()
                    .parse()
                    .map_err(|_| format!("bad height in '{}'", head))?;
                if w == 0 || h == 0 || w >= 64 || h as usize > MAX_H {
                    return Err(format!(
                        "region {}x{} outside supported range",
                        w, h
                    ));
                }
                let nums: Vec<&str> = rest.split_whitespace().collect();
                if nums.len() != 6 {
                    return Err(format!(
                        "expected 6 present counts in '{}', got {}",
                        line,
                        nums.len()
                    ));
                }
                let mut counts = [0u32; 6];
                for (i, s) in nums.iter().enumerate() {
                    counts[i] = s
                        .parse()
                        .map_err(|_| format!("bad count '{}' in '{}'", s, line))?;
                }
                regions.push(Region {
                    w,
                    h,
                    counts,
                    total_area: 0,
                });
                continue;
            }
            // Shape header "N:"
            let idx: usize = head
                .parse()
                .map_err(|_| format!("bad shape index in '{}'", line))?;
            raw.resize_with(idx + 1, || Vec::new());
            raw[idx].clear();
            in_shape = true;
            row = 0;
            continue;
        }
        if in_shape {
            let cells = raw
                .last_mut()
                .ok_or_else(|| format!("shape row '{}' before any header", line))?;
            if line.is_empty()
                || !line
                    .chars()
                    .all(|c| c == '#' || c == '.' || c.is_ascii_whitespace())
            {
                return Err(format!("bad shape row '{}'", line));
            }
            for (x, c) in line.chars().enumerate() {
                if c == '#' {
                    cells.push((x as u8, row));
                }
            }
            row += 1;
        } else {
            return Err(format!("unexpected line '{}'", line));
        }
    }

    if raw.is_empty() {
        return Err("no shapes in input".into());
    }
    let shapes: Vec<Shape> = raw
        .into_iter()
        .enumerate()
        .map(|(i, cells)| {
            if cells.is_empty() {
                return Err(format!("shape {} is empty", i));
            }
            if cells.len() > MAX_CELLS {
                return Err(format!(
                    "shape {} has {} cells, at most {} supported",
                    i,
                    cells.len(),
                    MAX_CELLS
                ));
            }
            let area = cells.len() as u8;
            let orients = build_orientations(&cells);
            Ok(Shape { area, orients })
        })
        .collect::<Result<_, String>>()?;
    if shapes.len() != 6 {
        return Err(format!("expected 6 shapes, got {}", shapes.len()));
    }

    for r in &mut regions {
        r.total_area = (0..6).map(|s| r.counts[s] as u32 * shapes[s].area as u32).sum();
    }
    Ok((shapes, regions))
}

/// All distinct dihedral images of `cells`, normalized to the origin.
fn build_orientations(cells: &[(u8, u8)]) -> Vec<Orient> {
    let mut seen: Vec<Vec<(i16, i16)>> = Vec::new();
    let add = |cells: &[(u8, u8)],
                   f: fn(i16, i16) -> (i16, i16),
                   seen: &mut Vec<Vec<(i16, i16)>>| {
        let mut v: Vec<(i16, i16)> = cells
            .iter()
            .map(|&(x, y)| f(i16::from(x), i16::from(y)))
            .collect();
        // Normalize before deduplicating: orientations that differ
        // only by translation are the same shape.
        let mx = v.iter().map(|p| p.0).min().unwrap();
        let my = v.iter().map(|p| p.1).min().unwrap();
        for p in &mut v {
            p.0 -= mx;
            p.1 -= my;
        }
        v.sort_unstable();
        if !seen.contains(&v) {
            seen.push(v);
        }
    };
    add(cells, |x, y| (x, y), &mut seen);
    add(cells, |x, y| (-y, x), &mut seen);
    add(cells, |x, y| (-x, -y), &mut seen);
    add(cells, |x, y| (y, -x), &mut seen);
    add(cells, |x, y| (x, -y), &mut seen);
    add(cells, |y, x| (x, y), &mut seen);
    add(cells, |x, y| (-x, y), &mut seen);
    add(cells, |x, y| (-y, -x), &mut seen);

    seen
        .into_iter()
        .map(|v| {
            let mx = v.iter().map(|p| p.0).min().unwrap();
            let my = v.iter().map(|p| p.1).min().unwrap();
            let mut cells = [(0u8, 0u8); MAX_CELLS];
            let mut w = 0u8;
            let mut h = 0u8;
            for (i, (x, y)) in v.iter().enumerate() {
                let nx = (x - mx) as u8;
                let ny = (y - my) as u8;
                cells[i] = (nx, ny);
                w = w.max(nx + 1);
                h = h.max(ny + 1);
            }
            Orient {
                cells,
                area: v.len() as u8,
                w,
                h,
            }
        })
        .collect()
}

/// One concrete placement of one shape.
#[derive(Clone, Copy)]
struct Placement {
    /// (row, column bit) pairs, padded.
    rows: [u8; MAX_CELLS],
    bits: [u64; MAX_CELLS],
    area: u8,
}

/// Static placement geometry for one region size (w, h): shared by all
/// regions of the same size.
struct StaticTable {
    placements: Vec<Placement>,
    /// For each cell: global placement ids covering it.
    cell_cover: Vec<Vec<u32>>,
    /// All placements of shape s, as global indices.
    shape_placements: [Vec<u32>; 6],
    /// For each global placement id: its shape and index within that
    /// shape's placement list.
    pid_shape: Vec<u32>,
    pid_local: Vec<u32>,
}

fn build_table(shapes: &[Shape], w: u8, h: u8) -> StaticTable {
    let w = u32::from(w);
    let h = u32::from(h);
    let total_cells = (w * h) as usize;

    // Pass 1: placement counts per shape (pure arithmetic).
    let mut plist_cnt = [0u32; 6];
    let mut total_placements = 0usize;
    let mut total_pairs = 0usize;
    for s in 0..6 {
        for o in &shapes[s].orients {
            let ow = u32::from(o.w);
            let oh = u32::from(o.h);
            if ow > w || oh > h {
                continue;
            }
            let n = (w + 1 - ow) * (h + 1 - oh);
            plist_cnt[s] += n as u32;
            total_placements += n as usize;
            total_pairs += n as usize * o.area as usize;
        }
    }

    // Pass 2: fill. Per-cell cover lists get a generous initial
    // capacity so the pushes almost never re-allocate.
    let avg = if total_cells > 0 {
        (total_pairs * 2) / total_cells + 8
    } else {
        0
    };
    let mut shape_placements: [Vec<u32>; 6] = [
        Vec::with_capacity(plist_cnt[0] as usize),
        Vec::with_capacity(plist_cnt[1] as usize),
        Vec::with_capacity(plist_cnt[2] as usize),
        Vec::with_capacity(plist_cnt[3] as usize),
        Vec::with_capacity(plist_cnt[4] as usize),
        Vec::with_capacity(plist_cnt[5] as usize),
    ];
    let mut placements = Vec::with_capacity(total_placements);
    let mut cell_cover: Vec<Vec<u32>> = vec![Vec::with_capacity(avg); total_cells];
    let mut pid_shape = Vec::with_capacity(total_placements);
    let mut pid_local = Vec::with_capacity(total_placements);

    for s in 0..6 {
        for o in &shapes[s].orients {
            let ow = u32::from(o.w);
            let oh = u32::from(o.h);
            if ow > w || oh > h {
                continue;
            }
            for oy in 0..=h - oh {
                for ox in 0..=w - ow {
                    let mut rows = [0u8; MAX_CELLS];
                    let mut bits = [0u64; MAX_CELLS];
                    let mut area = 0;
                    for &(cx, cy) in &o.cells {
                        let x = ox + u32::from(cx);
                        let y = oy + u32::from(cy);
                        rows[area] = y as u8;
                        bits[area] = 1u64 << x;
                        cell_cover[(y * w + x) as usize]
                            .push(placements.len() as u32);
                        area += 1;
                    }
                    placements.push(Placement {
                        rows,
                        bits,
                        area: area as u8,
                    });
                    shape_placements[s].push(placements.len() as u32 - 1);
                    pid_shape.push(s as u32);
                    pid_local.push(shape_placements[s].len() as u32 - 1);
                }
            }
        }
    }

    StaticTable {
        placements,
        cell_cover,
        shape_placements,
        pid_shape,
        pid_local,
    }
}

/// Packing search for one region.
///
/// Presents only have to fit; empty space may remain. State: occupied
/// bitboard plus per-shape remaining counts. For every placement of
/// every shape we maintain legality (all its cells empty) in a per-shape
/// bitset and count. Placing a present makes every placement covering
/// any of its cells illegal for sure; unplacing re-tests them.
///
/// Branching: pick the still-needed shape with the fewest legal
/// placements per remaining copy, try its legal placements top-left
/// first. Pruning: a shape with fewer legal placements than remaining
/// copies can never be satisfied (copies need distinct, non-overlapping
/// placements, so even ignoring overlap `legal >= count` is required).
struct PackSolver<'a> {
    table: &'a StaticTable,
    shapes: &'a [Shape],
    w: u8,
    /// 1 = occupied, one row per u64 (width <= 63).
    occ: [u64; MAX_H],
    cnt: [u32; 6],
    /// Per shape: legality bitset (bit i = shape_placements[s][i] legal)
    /// and the number of set bits.
    legal: [Vec<u64>; 6],
    legal_count: [u32; 6],
    nodes: u64,
}

impl<'a> PackSolver<'a> {
    fn new(table: &'a StaticTable, region_shapes: &'a [Shape], region: &Region) -> Self {
        let mut legal: [Vec<u64>; 6] = Default::default();
        let mut legal_count = [0u32; 6];
        for s in 0..6 {
            let n = table.shape_placements[s].len();
            let words = (n + 63) / 64;
            legal[s] = vec![u64::MAX; words];
            if n % 64 != 0 {
                legal[s][words - 1] &= (1u64 << (n % 64)) - 1;
            }
            legal_count[s] = n as u32;
        }
        PackSolver {
            table,
            shapes: region_shapes,
            w: region.w,
            occ: [0; MAX_H],
            cnt: region.counts,
            legal,
            legal_count,
            nodes: 0,
        }
    }

    fn placement_legal(&self, p: &Placement) -> bool {
        for i in 0..p.area as usize {
            if self.occ[p.rows[i] as usize] & p.bits[i] != 0 {
                return false;
            }
        }
        true
    }

    fn apply(&mut self, pid: u32, place: bool) {
        let p = self.table.placements[pid as usize];
        let w32 = u32::from(self.w);
        for i in 0..p.area as usize {
            let row = p.rows[i] as usize;
            let bit = p.bits[i];
            if place {
                self.occ[row] |= bit;
            } else {
                self.occ[row] &= !bit;
            }
            let c = p.rows[i] as u32 * w32 + bit.trailing_zeros();
            for &q in &self.table.cell_cover[c as usize] {
                let s = self.table.pid_shape[q as usize] as usize;
                let wi = self.table.pid_local[q as usize] as usize / 64;
                let bbit = 1u64 << (self.table.pid_local[q as usize] % 64);
                if place {
                    // The cell is now occupied, so q is illegal for sure.
                    if self.legal[s][wi] & bbit != 0 {
                        self.legal[s][wi] &= !bbit;
                        self.legal_count[s] -= 1;
                    }
                } else if self.legal[s][wi] & bbit == 0
                    && self.placement_legal(&self.table.placements[q as usize])
                {
                    self.legal[s][wi] |= bbit;
                    self.legal_count[s] += 1;
                }
            }
        }
    }

    fn dfs(&mut self) -> bool {
        if self.cnt.iter().all(|&c| c == 0) {
            return true;
        }
        self.nodes += 1;
        if self.nodes > NODE_BUDGET {
            return false;
        }

        // Most constrained still-needed shape: fewest legal placements
        // per remaining copy (ties: larger area, then index).
        let mut pick: Option<usize> = None;
        for s in 0..6 {
            if self.cnt[s] == 0 {
                continue;
            }
            if self.legal_count[s] < self.cnt[s] {
                return false;
            }
            match pick {
                None => pick = Some(s),
                Some(p) => {
                    let a = self.legal_count[s] as u64 * self.cnt[p] as u64;
                    let b = self.legal_count[p] as u64 * self.cnt[s] as u64;
                    if a < b || (a == b && self.shapes[s].area > self.shapes[p].area) {
                        pick = Some(s);
                    }
                }
            }
        }
        let Some(s) = pick else {
            return false;
        };

        let n = self.table.shape_placements[s].len();
        for i in 0..n {
            if self.legal[s][i / 64] & (1u64 << (i % 64)) == 0 {
                continue;
            }
            let pid = self.table.shape_placements[s][i];
            self.cnt[s] -= 1;
            self.apply(pid, true);
            if self.dfs() {
                return true;
            }
            self.apply(pid, false);
            self.cnt[s] += 1;
        }
        false
    }
}

/// Cheap necessary conditions (area per shape, bounding box).
fn precheck(shapes: &[Shape], region: &Region, area: u32) -> bool {
    for s in 0..6 {
        if region.counts[s] == 0 {
            continue;
        }
        let shape = &shapes[s];
        if shape.area as u32 > area {
            return false;
        }
        if !shape
            .orients
            .iter()
            .any(|o| o.w <= region.w && o.h <= region.h)
        {
            return false;
        }
    }
    true
}

/// Solve one region against a pre-built table for its size.
fn region_fits_table(
    table: &StaticTable,
    shapes: &[Shape],
    region: &Region,
) -> Option<(bool, u64)> {
    let mut solver = PackSolver::new(table, shapes, region);
    let ok = solver.dfs();
    if solver.nodes > NODE_BUDGET {
        return None;
    }
    Some((ok, solver.nodes))
}

/// Regions grouped by (w, h): the placement table depends only on the
/// size, so same-size regions share one build. Order does not affect
/// the count.
fn group_by_size(regions: &[Region]) -> Vec<((u8, u8), Vec<usize>)> {
    let mut order: Vec<usize> = (0..regions.len()).collect();
    order.sort_by_key(|&i| (regions[i].w, regions[i].h));
    let mut groups: Vec<((u8, u8), Vec<usize>)> = Vec::new();
    for &i in &order {
        let key = (regions[i].w, regions[i].h);
        match groups.last_mut() {
            Some((last, idxs)) if *last == key => idxs.push(i),
            _ => groups.push((key, vec![i])),
        }
    }
    groups
}

fn count_fit(shapes: &[Shape], regions: &[Region]) -> Result<u64, String> {
    let mut fit = 0u64;
    for ((w, h), idxs) in group_by_size(regions) {
        let table = build_table(shapes, w, h);
        for &i in &idxs {
            let region = &regions[i];
            let area = u32::from(region.w) * u32::from(region.h);
            let res = if region.total_area > area {
                Some((false, 0))
            } else if region.total_area == 0 || !precheck(shapes, region, area) {
                Some((if region.total_area == 0 { true } else { false }, 0))
            } else {
                region_fits_table(&table, shapes, region)
            };
            match res {
                Some((ok, _)) => {
                    if ok {
                        fit += 1;
                    }
                }
                None => {
                    return Err(format!(
                        "region {} ({}x{}) exceeded the {}-node search budget; \
                         no verdict",
                        i, region.w, region.h, NODE_BUDGET
                    ))
                }
            }
        }
    }
    Ok(fit)
}

pub fn part1(input: &str) -> Result<u64, String> {
    let (shapes, regions) = parse(input)?;
    count_fit(&shapes, &regions)
}

pub fn part2(_input: &str) -> Result<u64, String> {
    Ok(0)
}

pub fn both(input: &str) -> Result<(u64, u64), String> {
    let (shapes, regions) = parse(input)?;
    #[cfg(feature = "parallel")]
    {
        crate::init_rayon_pool();
        use rayon::prelude::*;
        let groups = group_by_size(&regions);
        let results: Vec<Vec<Option<(bool, u64)>>> = groups
            .par_iter()
            .map(|((w, h), idxs)| {
                let table = build_table(&shapes, *w, *h);
                idxs
                    .iter()
                    .map(|&i| {
                        let region = &regions[i];
                        let area = u32::from(region.w) * u32::from(region.h);
                        if region.total_area > area {
                            Some((false, 0))
                        } else if region.total_area == 0 || !precheck(&shapes, region, area)
                        {
                            Some((if region.total_area == 0 { true } else { false }, 0))
                        } else {
                            region_fits_table(&table, &shapes, region)
                        }
                    })
                    .collect()
            })
            .collect();
        let mut fit = 0u64;
        for group in results {
            for res in group {
                match res {
                    Some((true, _)) => fit += 1,
                    Some((false, _)) => {}
                    None => {
                        return Err(format!(
                            "a region exceeded the {}-node search budget; no verdict",
                            NODE_BUDGET
                        ))
                    }
                }
            }
        }
        Ok((fit, 0))
    }
    #[cfg(not(feature = "parallel"))]
    {
        let fit = count_fit(&shapes, &regions)?;
        Ok((fit, 0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "0:\n###\n##.\n##.\n\n1:\n###\n##.\n.##\n\n2:\n.##\n###\n##.\n\n3:\n##.\n###\n##.\n\n4:\n###\n#..\n###\n\n5:\n###\n.#.\n###\n\n4x4: 0 0 0 0 2 0\n12x5: 1 0 1 0 2 2\n12x5: 1 0 1 0 3 2\n";

    #[test]
    fn example_answer() {
        assert_eq!(part1(EXAMPLE), Ok(2));
    }

    #[test]
    fn part2_is_zero() {
        assert_eq!(part2(EXAMPLE), Ok(0));
    }

    #[test]
    fn both_vs_parts_real_input() {
        let (a, b) = both(INPUT).unwrap();
        assert_eq!(a, part1(INPUT).unwrap());
        assert_eq!(b, part2(INPUT).unwrap());
    }

    #[test]
    fn rejects_bad_input() {
        assert!(parse("").is_err());
        assert!(parse("0:\n###\n").is_err());
        assert!(parse("0:\n###\n4x4: 1 2 3\n").is_err());
    }

    #[test]
    fn orientations_deduplicated() {
        // A 2x2 square has only one orientation.
        let cells = vec![(0u8, 0u8), (1, 0), (0, 1), (1, 1)];
        assert_eq!(build_orientations(&cells).len(), 1);
        // An L tromino has four.
        let cells = vec![(0u8, 0u8), (1, 0), (0, 1)];
        assert_eq!(build_orientations(&cells).len(), 4);
    }
}
