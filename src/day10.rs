//! Day 10: Factory
//!
//! One machine per input line: `[diagram] (buttons) ... {targets}`.
//!
//! Part 1: a press toggles its lights, so the system is over GF(2);
//! find the minimum-Hamming-weight solution of `A x = t`. With at
//! most 13 buttons, enumerate the 2^13 parity vectors in Gray code
//! (one XOR per step).
//!
//! Part 2: a press increments its counters; find min `sum x_b` s.t.
//! `A x = t`, `x_b >= 0`, solved by branch and bound over
//! `(active buttons, deficit vector)` states:
//!
//! - machine-level reductions: useless or identical buttons are
//!   merged, counters with identical button-covers are merged (or the
//!   machine is proven infeasible), coverless counters are dropped;
//! - state reductions: a zero counter bans every active button that
//!   touches it; a counter with exactly one active button forces that
//!   button's value (added to the forced cost);
//! - lower bound: the Farkas bound, the max over all non-empty
//!   counter subsets U of ceil(def(U) / max coverage of U by one
//!   active button); it also detects infeasibility exactly (a
//!   zero-coverage U is implied by a zero-coverage singleton);
//! - a greedy run (plain, and with each single button disabled)
//!   supplies the initial upper bound;
//! - memoization on states. The root is special: while a feasible
//!   solution is known the root can never be pruned (any prune at the
//!   root contradicts `optimum <= best`), so the value returned at the
//!   root is the exact optimum; a `None` root falls back to the
//!   greedy value, which is then provably optimal.

pub static INPUT: &str = include_str!("../inputs/10.txt");

struct Machine {
    lights: u32,
    /// each button as a mask over lights (part 1) / counters (part 2)
    buttons: Vec<u32>,
    targets: Vec<u32>,
}

fn parse(input: &str) -> Result<Vec<Machine>, String> {
    let mut machines = Vec::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Some((rest, targets_part)) = line.split_once('{') else {
            return Err(format!("missing {{ in '{}'", line));
        };
        let targets_part = targets_part
            .strip_suffix('}')
            .ok_or_else(|| format!("missing }} in '{}'", line))?;
        let targets: Vec<u32> = targets_part
            .split(',')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(|s| {
                s.parse().map_err(|_| format!("bad target '{}' in '{}'", s, line))
            })
            .collect::<Result<_, _>>()?;

        let Some((pre, rest)) = rest.split_once('[') else {
            return Err(format!("missing [ in '{}'", line));
        };
        let _ = pre;
        let Some((diagram, rest)) = rest.split_once(']') else {
            return Err(format!("missing ] in '{}'", line));
        };
        let mut lights = 0u32;
        for (i, c) in diagram.bytes().enumerate() {
            match c {
                b'.' => {}
                b'#' => lights |= 1 << i,
                c => {
                    return Err(format!(
                        "bad diagram char '{}' in '{}'",
                        c as char, line
                    ))
                }
            }
        }

        let mut buttons = Vec::new();
        for part in rest.split(')') {
            let part = part.trim();
            let Some(inner) = part.strip_prefix('(') else {
                continue;
            };
            let mut mask = 0u32;
            for s in inner.split(',') {
                let s = s.trim();
                if s.is_empty() {
                    continue;
                }
                let v: u32 = s
                    .parse()
                    .map_err(|_| format!("bad button index '{}' in '{}'", s, line))?;
                mask |= 1 << v;
            }
            buttons.push(mask);
        }
        if buttons.is_empty() {
            return Err(format!("no buttons in '{}'", line));
        }

        machines.push(Machine {
            lights,
            buttons,
            targets,
        });
    }
    if machines.is_empty() {
        return Err("no machines in input".into());
    }
    Ok(machines)
}

/// Part 1 for one machine: min-weight GF(2) solution, Gray-code
/// enumeration (one XOR + one popcount delta per parity vector).
fn machine_part1(m: &Machine) -> Option<u64> {
    let n = m.buttons.len() as u32;
    if n > 13 {
        return None;
    }
    let mut best = n as u64 + 1;
    let mut x = 0u32;
    let mut mask = 0u32;
    let mut w = 0u64;
    if m.lights == 0 {
        best = 0;
    }
    for g in 1u32..(1u32 << n) {
        // Gray(g) ^ Gray(g-1) is the single bit at ctz(g).
        let b = g.trailing_zeros() as usize;
        let bit = 1u32 << b;
        x ^= m.buttons[b];
        if mask & bit != 0 {
            mask ^= bit;
            w -= 1;
        } else {
            mask |= bit;
            w += 1;
        }
        if w < best && x == m.lights {
            best = w;
        }
    }
    if best > n as u64 {
        None
    } else {
        Some(best)
    }
}

/// Reduced part 2 structure for one machine.
struct Reduced {
    /// distinct button masks over the kept counters
    buttons: [u32; 13],
    n: usize,
    m: usize,
    /// target of each kept counter
    targets: [u32; 10],
    /// cover[i]: mask of buttons touching counter i
    cover: [u32; 10],
    /// cov[b * 1024 + u] = popcount(buttons[b] & u) for the Farkas bound
    cov: [u8; 13 * 1024],
}

fn reduce_machine(buttons: &[u32], targets: &[u32]) -> Option<Reduced> {
    let n0 = buttons.len();
    let m0 = targets.len();
    if n0 > 13 || m0 > 10 {
        return None;
    }

    // Drop useless buttons, merge identical ones.
    let mut btns: Vec<u32> = Vec::with_capacity(n0);
    for &b in buttons {
        if b != 0 && !btns.contains(&b) {
            btns.push(b);
        }
    }

    // cover[i] over the kept buttons.
    let mut cover: [u32; 10] = [0; 10];
    for (b, &btn) in btns.iter().enumerate() {
        let mut x = btn;
        while x != 0 {
            let i = x.trailing_zeros() as usize;
            if i < m0 {
                cover[i] |= 1u32 << b;
            }
            x &= x - 1;
        }
    }

    // Merge counters with identical covers; drop coverless ones.
    let mut map: [i16; 10] = [-1; 10];
    let mut kept: Vec<usize> = Vec::with_capacity(m0);
    for i in 0..m0 {
        if cover[i] == 0 {
            if targets[i] != 0 {
                return None; // unreachable positive target
            }
            continue;
        }
        match kept.iter().find(|&&k| cover[k] == cover[i]) {
            Some(&k) => {
                if targets[k] != targets[i] {
                    return None; // equal covers, unequal targets
                }
                map[i] = map[k];
            }
            None => {
                map[i] = kept.len() as i16;
                kept.push(i);
            }
        }
    }
    let m = kept.len();
    let mut targets_arr = [0u32; 10];
    for (j, &i) in kept.iter().enumerate() {
        targets_arr[j] = targets[i];
    }

    // Remap buttons onto the kept counters; re-dedup.
    let mut new_btns: Vec<u32> = Vec::with_capacity(btns.len());
    for &b in &btns {
        let mut nb = 0u32;
        let mut x = b;
        while x != 0 {
            let i = x.trailing_zeros() as usize;
            if i < m0 {
                nb |= 1u32 << (map[i] as u32);
            }
            x &= x - 1;
        }
        if nb != 0 && !new_btns.contains(&nb) {
            new_btns.push(nb);
        }
    }
    let n = new_btns.len();

    // Rebuild covers for the new indices and the Farkas table.
    let mut cover2: [u32; 10] = [0; 10];
    let mut buttons_arr = [0u32; 13];
    for (b, &btn) in new_btns.iter().enumerate() {
        buttons_arr[b] = btn;
        let mut x = btn;
        while x != 0 {
            let i = x.trailing_zeros() as usize;
            cover2[i] |= 1u32 << b;
            x &= x - 1;
        }
    }
    let mut cov = [0u8; 13 * 1024];
    for b in 0..n {
        for u in 1..1024 {
            cov[b * 1024 + u] = (buttons_arr[b] & u as u32).count_ones() as u8;
        }
    }
    Some(Reduced {
        buttons: buttons_arr,
        n,
        m,
        targets: targets_arr,
        cover: cover2,
        cov,
    })
}

/// One memoized state: the minimal remaining cost found (path
/// independent) and the smallest cost-so-far under which the state was
/// fully explored. A revisit with a strictly smaller cost re-explores
/// (its prune is weaker, so the stored value may be inflated).
struct MemoEntry {
    value: Option<u32>,
    explored_at: u32,
}

/// Part 2 branch and bound for one machine.
struct Solver<'a> {
    r: &'a Reduced,
    /// best (smallest) complete cost found so far
    best: u32,
    nodes: u64,
    memo: std::collections::HashMap<(u32, [u32; 10]), MemoEntry>,
}

impl<'a> Solver<'a> {
    /// Deterministic reductions on a state. `def` is mutated in place.
    /// Returns `(active, forced cost)` or None if infeasible.
    fn reduce_state(&self, active: u32, def: &mut [u32; 10]) -> Option<(u32, u32)> {
        let mut active = active;
        let mut forced = 0u32;
        loop {
            let mut changed = false;
            // Zero counters ban every active button touching them.
            for i in 0..self.r.m {
                if def[i] == 0 {
                    let banned = self.r.cover[i] & active;
                    if banned != 0 {
                        active &= !banned;
                        changed = true;
                    }
                }
            }
            // A counter with one active button forces its value.
            let mut did_force = false;
            for i in 0..self.r.m {
                if def[i] > 0 {
                    let s = self.r.cover[i] & active;
                    if s == 0 {
                        return None;
                    }
                    if s & (s - 1) == 0 {
                        let b = s.trailing_zeros() as usize;
                        let x = def[i];
                        let mut bad = false;
                        let mut bt = self.r.buttons[b];
                        while bt != 0 {
                            let j = bt.trailing_zeros() as usize;
                            if def[j] < x {
                                bad = true;
                            }
                            bt &= bt - 1;
                        }
                        if bad {
                            return None;
                        }
                        let mut bt = self.r.buttons[b];
                        while bt != 0 {
                            let j = bt.trailing_zeros() as usize;
                            def[j] -= x;
                            bt &= bt - 1;
                        }
                        active &= !s;
                        forced += x;
                        did_force = true;
                        break;
                    }
                }
            }
            if did_force {
                continue;
            }
            if !changed {
                return Some((active, forced));
            }
        }
    }

    /// Farkas subset bound: max over non-empty counter subsets U of
    /// ceil(def(U) / max coverage of U by one active button). None if
    /// some counter has zero active coverage (infeasible). Stops early
    /// once the bound exceeds `limit` (= best - forced, so the caller
    /// prunes).
    fn subset_bound(&self, active: u32, def: &[u32; 10], limit: u32) -> Option<u32> {
        let m = self.r.m;
        let mut sum = [0u32; 1 << 10];
        for u in 1..(1usize << m) {
            let low = u & u.wrapping_neg();
            sum[u] = sum[u ^ low] + def[low.trailing_zeros() as usize];
        }
        let all = (1u32 << m) - 1;
        let mut lb = 0u32;
        let mut u = 1u32;
        while u <= all {
            let s = sum[u as usize];
            if s > 0 {
                let full = u.count_ones();
                let mut delta = 0u8;
                let mut bits = active;
                while bits != 0 {
                    let low = bits & bits.wrapping_neg();
                    let b = low.trailing_zeros() as usize;
                    bits ^= low;
                    let c = self.r.cov[b * 1024 + u as usize];
                    if c > delta {
                        delta = c;
                        if u32::from(delta) == full {
                            break;
                        }
                    }
                }
                if delta == 0 {
                    return None;
                }
                let cand = (s + u32::from(delta) - 1) / u32::from(delta);
                if cand > lb {
                    lb = cand;
                    if lb > limit {
                        return Some(lb);
                    }
                }
            }
            u += 1;
        }
        Some(lb)
    }

    /// LP relaxation bound: min 1ᵀx s.t. A_active x = def, x >= 0,
    /// computed exactly-enough by enumerating basic solutions (all
    /// column subsets of size = column rank; every LP vertex has at
    /// most `rank` positive components and is attained by one of
    /// these subsets). None = LP infeasible, hence state infeasible.
    /// f64 with tolerances: true zero components land within ~1e-12,
    /// true non-zeros are rationals with denominator bounded by a
    /// determinant (>= ~2e-6 away from zero), so the 1e-6 cutoffs are
    /// safe; the caller compares with a margin above the ~1e-9 error.
    fn lp_bound(&self, active: u32, def: &[u32; 10]) -> Option<f64> {
        let r = self.r;
        let mut rows = [0u8; 10];
        let mut m2 = 0usize;
        for i in 0..r.m {
            if def[i] > 0 {
                rows[m2] = i as u8;
                m2 += 1;
            }
        }
        if m2 == 0 {
            return Some(0.0);
        }
        let mut bidx = [0u8; 13];
        let mut n2 = 0usize;
        let mut bits = active;
        while bits != 0 {
            let low = bits & bits.wrapping_neg();
            bidx[n2] = low.trailing_zeros() as u8;
            n2 += 1;
            bits ^= low;
        }
        if n2 == 0 {
            return None;
        }
        // A: m2 x n2.
        let mut a: [[f64; 13]; 10] = [[0.0; 13]; 10];
        for i in 0..m2 {
            for j in 0..n2 {
                let m = r.buttons[bidx[j] as usize];
                a[i][j] = ((m >> rows[i]) & 1) as f64;
            }
        }
        // Column rank.
        let mut rank = 0usize;
        {
            let mut tmp = a;
            for c in 0..n2 {
                if rank == m2 {
                    break;
                }
                let mut piv = rank;
                let mut best = tmp[rank][c].abs();
                for i in (rank + 1)..m2 {
                    let v = tmp[i][c].abs();
                    if v > best {
                        best = v;
                        piv = i;
                    }
                }
                if best < 1e-9 {
                    continue;
                }
                tmp.swap(piv, rank);
                let pv = tmp[rank][c];
                for i in 0..m2 {
                    if i != rank && tmp[i][c] != 0.0 {
                        let f = tmp[i][c] / pv;
                        for j in c..n2 {
                            tmp[i][j] -= f * tmp[rank][j];
                        }
                    }
                }
                rank += 1;
            }
        }
        if rank == 0 {
            return None;
        }
        // Enumerate size-`rank` column subsets (next-combination).
        let mut comb: Vec<usize> = (0..rank).collect();
        let mut best = f64::INFINITY;
        let mut mm: [[f64; 13]; 10] = [[0.0; 13]; 10];
        'outer: loop {
            for i in 0..m2 {
                for j in 0..rank {
                    mm[i][j] = a[i][comb[j]];
                }
                mm[i][rank] = def[rows[i] as usize] as f64;
            }
            if let Some(cost) = Self::solve_basic(&mut mm, m2, rank) {
                if cost < best {
                    best = cost;
                }
            }
            let mut i = rank;
            loop {
                i -= 1;
                comb[i] += 1;
                if comb[i] + (rank - i) <= n2 {
                    for j in (i + 1)..rank {
                        comb[j] = comb[j - 1] + 1;
                    }
                    continue 'outer;
                }
                if i == 0 {
                    break 'outer;
                }
            }
        }
        if best.is_finite() {
            Some(best)
        } else {
            None
        }
    }

    /// Gauss-Jordan on the augmented (m2 x rank) system built in `mm`
    /// (rhs in column `rank`). Returns the cost if the system is
    /// consistent and the unique solution is non-negative.
    fn solve_basic(mm: &mut [[f64; 13]; 10], m2: usize, rank: usize) -> Option<f64> {
        let mut rk = 0usize;
        for c in 0..rank {
            let mut piv = rk;
            let mut best = mm[rk][c].abs();
            for i in (rk + 1)..m2 {
                let v = mm[i][c].abs();
                if v > best {
                    best = v;
                    piv = i;
                }
            }
            if best < 1e-9 {
                return None; // singular subset
            }
            mm.swap(piv, rk);
            let pv = mm[rk][c];
            for i in 0..m2 {
                if i != rk && mm[i][c] != 0.0 {
                    let f = mm[i][c] / pv;
                    for j in c..=rank {
                        mm[i][j] -= f * mm[rk][j];
                    }
                }
            }
            rk += 1;
        }
        for i in rk..m2 {
            if mm[i][rank].abs() > 1e-6 {
                return None; // inconsistent
            }
        }
        let mut cost = 0f64;
        for i in 0..rk {
            let v = mm[i][rank] / mm[i][i];
            if v < -1e-6 {
                return None;
            }
            cost += v.max(0.0);
        }
        Some(cost)
    }

    /// Greedy completion: repeatedly press the most impactful button of
    /// the tightest counter at its maximum value. Returns a complete
    /// cost or None if the heuristic gets stuck.
    fn greedy(&self, def0: [u32; 10], active0: u32, disabled: u32) -> Option<u32> {
        let r = self.r;
        let mut active = active0 & !disabled;
        let mut def = def0;
        let mut cost = 0u32;
        while (0..r.m).any(|i| def[i] > 0) {
            let Some((active2, forced)) = self.reduce_state(active, &mut def) else {
                return None;
            };
            active = active2;
            cost += forced;
            if (0..r.m).all(|i| def[i] == 0) {
                return Some(cost);
            }
            // Tightest counter: fewest active buttons, then largest def.
            let mut pi = 0usize;
            let mut pk = u32::MAX;
            for i in 0..r.m {
                if def[i] > 0 {
                    let z = (r.cover[i] & active).count_ones();
                    if z < pk {
                        pk = z;
                        pi = i;
                    }
                }
            }
            // Most impactful button of that counter.
            let mut bits = r.cover[pi] & active;
            let mut b0 = 0usize;
            let mut best_impact = 0u32;
            while bits != 0 {
                let low = bits & bits.wrapping_neg();
                let b = low.trailing_zeros() as usize;
                bits ^= low;
                let mut impact = 0u32;
                let mut bt = r.buttons[b];
                while bt != 0 {
                    let j = bt.trailing_zeros() as usize;
                    impact += def[j];
                    bt &= bt - 1;
                }
                if impact > best_impact {
                    best_impact = impact;
                    b0 = b;
                }
            }
            let mut xmax = u32::MAX;
            let mut bt = r.buttons[b0];
            while bt != 0 {
                let j = bt.trailing_zeros() as usize;
                xmax = xmax.min(def[j]);
                bt &= bt - 1;
            }
            cost += xmax;
            let mut bt = r.buttons[b0];
            while bt != 0 {
                let j = bt.trailing_zeros() as usize;
                def[j] -= xmax;
                bt &= bt - 1;
            }
            // A covered counter just hit zero, so the next reduce
            // bans b0 automatically; no manual ban needed.
        }
        Some(cost)
    }

    /// Minimal cost from the state `(active, def)` onward, or None if
    /// the state is infeasible or cannot beat the current best.
    /// `cost` is the cost already committed from the root to this
    /// state: only `cost + <returned value>` is a total solution cost,
    /// and the upper bound is maintained over those totals.
    fn solve_state(&mut self, active: u32, def: [u32; 10], cost: u32) -> Option<u32> {
        self.nodes += 1;
        let key = (active, def);
        if let Some(entry) = self.memo.get(&key) {
            if cost >= entry.explored_at {
                return entry.value;
            }
            // Cheaper path than any earlier exploration: redo the
            // state (the stored value was computed under a stronger
            // prune and may be inflated).
        }
        let mut def2 = def;
        let Some((active, forced)) = self.reduce_state(active, &mut def2) else {
            self.memo.insert(key, MemoEntry { value: None, explored_at: 0 });
            return None;
        };
        let cost2 = cost + forced;
        if (0..self.r.m).all(|i| def2[i] == 0) {
            // A complete solution: tighten the upper bound (total
            // cost from the root).
            if cost2 < self.best {
                self.best = cost2;
            }
            self.memo.insert(key, MemoEntry { value: Some(forced), explored_at: 0 });
            return Some(forced);
        }
        if cost2 >= self.best {
            // Cannot strictly improve best. Not memoized: the
            // decision depends on best, which only decreases.
            return None;
        }
        let Some(sb) = self.subset_bound(active, &def2, self.best - cost2) else {
            self.memo.insert(key, MemoEntry { value: None, explored_at: 0 });
            return None;
        };
        if sb > self.best - cost2 {
            // Pruned; not memoized (an entry would claim
            // infeasibility, which this is not).
            return None;
        }
        // Strong bound for states that the cheap one does not
        // resolve; enabled only once this machine's search shows it
        // needs it (easy machines never pay the cost).
        if self.nodes > 64 {
            match self.lp_bound(active, &def2) {
                Some(lb) => {
                    if (cost2 as f64) + lb >= self.best as f64 - 1e-6 {
                        return None;
                    }
                }
                None => {
                    self.memo
                        .insert(key, MemoEntry { value: None, explored_at: 0 });
                    return None;
                }
            }
        }
        let Some(additional) = self.branch(active, &def2, cost2) else {
            self.memo.insert(key, MemoEntry { value: None, explored_at: 0 });
            return None;
        };
        let total = forced + additional;
        self.memo.insert(key, MemoEntry { value: Some(total), explored_at: cost });
        Some(total)
    }

    /// Branch on the most impactful button of the tightest counter,
    /// trying every value 0..=xmax. Returns the min additional cost
    /// over the values, or None if no value yields a usable solution.
    fn branch(&mut self, active: u32, def: &[u32; 10], cost: u32) -> Option<u32> {
        let r = self.r;
        // Tightest counter: fewest active buttons, then largest def.
        let mut pi = 0usize;
        let mut pk = (u32::MAX, 0u32);
        for i in 0..r.m {
            if def[i] > 0 {
                let z = (r.cover[i] & active).count_ones();
                let k = (z, u32::MAX - def[i]);
                if k < pk {
                    pk = k;
                    pi = i;
                }
            }
        }
        if pk.0 == u32::MAX {
            return None;
        }
        // Candidate buttons touching pi, ordered by impact (desc).
        let mut cands: [(u32, usize); 13] = [(0, 0); 13];
        let mut nc = 0usize;
        let mut bits = r.cover[pi] & active;
        while bits != 0 {
            let low = bits & bits.wrapping_neg();
            let b = low.trailing_zeros() as usize;
            bits ^= low;
            let mut impact = 0u32;
            let mut bt = r.buttons[b];
            while bt != 0 {
                let j = bt.trailing_zeros() as usize;
                impact += def[j];
                bt &= bt - 1;
            }
            cands[nc] = (impact, b);
            nc += 1;
        }
        cands[..nc].sort_unstable_by_key(|&(imp, _)| std::cmp::Reverse(imp));
        let (_, b0) = cands[0];

        // Domain of b0: it cannot exceed the smallest def it covers.
        let mut xmax = u32::MAX;
        let mut bt = r.buttons[b0];
        while bt != 0 {
            let j = bt.trailing_zeros() as usize;
            xmax = xmax.min(def[j]);
            bt &= bt - 1;
        }

        let mut best_here: Option<u32> = None;
        for x in (0..=xmax).rev() {
            let mut d2 = *def;
            let mut bt = r.buttons[b0];
            while bt != 0 {
                let j = bt.trailing_zeros() as usize;
                d2[j] -= x;
                bt &= bt - 1;
            }
            if let Some(sub) = self.solve_state(active & !(1u32 << b0), d2, cost + x) {
                let cand = sub + x;
                best_here = Some(match best_here {
                    Some(cur) => cur.min(cand),
                    None => cand,
                });
                if best_here == Some(0) {
                    break;
                }
            }
        }
        best_here
    }
}

/// Part 2 for one machine: min sum x_b s.t. each counter i reaches
/// exactly t_i, x_b >= 0. Returns `(cost, nodes)`.
fn solve_machine(buttons: &[u32], targets: &[u32]) -> Option<(u32, u64)> {
    let r = reduce_machine(buttons, targets)?;
    if r.m == 0 {
        return Some((0, 0));
    }
    let def0 = r.targets;
    let active0 = (1u32 << r.n) - 1;

    let mut solver = Solver {
        r: &r,
        best: u32::MAX,
        nodes: 0,
        memo: std::collections::HashMap::new(),
    };

    // Upper bounds: plain greedy, then greedy with each button disabled.
    if let Some(g) = solver.greedy(def0, active0, 0) {
        solver.best = g;
    }
    for b in 0..r.n {
        if let Some(g) = solver.greedy(def0, active0, 1u32 << b) {
            solver.best = solver.best.min(g);
        }
    }

    let ans = match solver.solve_state(active0, def0, 0) {
        Some(a) => a,
        None if solver.best != u32::MAX => solver.best,
        None => return None,
    };
    Some((ans, solver.nodes))
}

pub fn part1(input: &str) -> Result<u64, String> {
    let machines = parse(input)?;
    let mut total = 0u64;
    for m in &machines {
        total += machine_part1(m).ok_or("part 1 infeasible machine")?;
    }
    Ok(total)
}

pub fn part2(input: &str) -> Result<u64, String> {
    let machines = parse(input)?;
    let mut total = 0u64;
    for (idx, m) in machines.iter().enumerate() {
        let (r, _) = solve_machine(&m.buttons, &m.targets)
            .ok_or_else(|| format!("part 2 infeasible machine {}", idx))?;
        total += r as u64;
    }
    Ok(total)
}

pub fn both(input: &str) -> Result<(u64, u64), String> {
    let machines = parse(input)?;
    let mut t1 = 0u64;
    let mut t2 = 0u64;
    for m in &machines {
        t1 += machine_part1(m).ok_or("part 1 infeasible machine")?;
        let (c2, _) = solve_machine(&m.buttons, &m.targets)
            .ok_or_else(|| "part 2 infeasible machine".to_string())?;
        t2 += c2 as u64;
    }
    Ok((t1, t2))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}\n\
                          [...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}\n\
                          [.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}\n";

    #[test]
    fn example_answers() {
        assert_eq!(part1(EXAMPLE), Ok(7));
        assert_eq!(part2(EXAMPLE), Ok(33));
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
        assert!(parse("[#] (0) {x}\n").is_err());
    }

    /// Brute force by DP over the target lattice: dp[v] = min presses to
    /// reach v from 0, transitions add one button. Exact and
    /// exponential only in the product of the targets (tiny here).
    fn brute_part2(buttons: &[u32], targets: &[u32]) -> Option<u32> {
        let m = targets.len();
        let dims: Vec<usize> = targets.iter().map(|&t| t as usize + 1).collect();
        let flat: Vec<usize> = {
            let mut f = vec![1usize; m + 1];
            for i in (0..m).rev() {
                f[i] = f[i + 1] * dims[i];
            }
            f
        };
        let total = flat[0];
        let mut dp = vec![u32::MAX / 2; total];
        dp[0] = 0;
        // Every transition strictly increases the flat index, so a single
        // ascending pass is a valid topological order: dp[v] is final
        // when v is processed.
        for v in 0..total {
            let cur = dp[v];
            for &b in buttons {
                // Decode v into mixed-radix digits.
                let mut digits = [0u32; 10];
                let mut rem = v;
                for i in 0..m {
                    digits[i] = (rem / flat[i + 1]) as u32;
                    rem %= flat[i + 1];
                }
                let mut x = b;
                let mut add = 0usize;
                let mut ok = true;
                while x != 0 {
                    let j = x.trailing_zeros() as usize;
                    if digits[j] + 1 > targets[j] {
                        ok = false;
                        break;
                    }
                    add += flat[j + 1];
                    x &= x - 1;
                }
                if ok {
                    let nv = v + add;
                    if dp[nv] > cur + 1 {
                        dp[nv] = cur + 1;
                    }
                }
            }
        }
        // index of target vector
        let mut idx = 0usize;
        for i in 0..m {
            idx += targets[i] as usize * flat[i + 1];
        }
        if dp[idx] >= u32::MAX / 2 {
            None
        } else {
            Some(dp[idx])
        }
    }

    #[test]
    fn fuzz_matches_brute_force() {
        // Deterministic LCG.
        let mut state: u64 = 0x2545F4914F6CDD1D;
        let mut rnd = move || {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (state >> 33) as u32
        };
        for _ in 0..300 {
            let n = 1 + (rnd() % 6) as usize;
            let m = 1 + (rnd() % 4) as usize;
            let mut buttons: Vec<u32> = Vec::new();
            for _ in 0..n {
                let mut mask = 0u32;
                for i in 0..m {
                    if rnd() % 3 != 0 {
                        mask |= 1 << i;
                    }
                }
                if mask != 0 {
                    buttons.push(mask);
                }
            }
            if buttons.is_empty() {
                continue;
            }
            let targets: Vec<u32> = (0..m).map(|_| rnd() % 9).collect();
            let expected = brute_part2(&buttons, &targets);
            let got = solve_machine(&buttons, &targets).map(|(c, _)| c);
            assert_eq!(
                got, expected,
                "mismatch: buttons={buttons:?} targets={targets:?}"
            );
        }
    }
}
