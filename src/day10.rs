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
//! `A x = t`, `x_b >= 0`, solved exactly with an all-integer pipeline:
//!
//! - machine-level reduction: counters with identical button-covers
//!   are merged (equal covers with unequal targets is infeasible; an
//!   uncovered counter must be 0), empty buttons are dropped, and a
//!   forcing fixed point: a counter covered by exactly one button
//!   forces that button's value (added to the forced cost);
//! - connected components of the (buttons, counters) incidence graph
//!   are solved independently;
//! - per component: rational RREF of `A x = t` gives the general
//!   solution `x = P + V z` (d = nullity); scaling by D = lcm of all
//!   denominators, integrality of x is the per-button congruence
//!   system `V'[b].z == -P'[b] (mod D)`, solved by sequential
//!   single-congruence substitution (`solve_congr`); its kernel gives
//!   all integer solutions `x = x0 + N s` with exact integer `x0`, `N`;
//! - minimize the affine objective `w0 + w.s` over
//!   `{s in Z^d : x0 + N s >= 0}` by a cost-level sweep: the cost of
//!   a feasible s is `1^T x >= 0`, and every level slice
//!   `{s : w.s = c - w0} intersect P` is bounded (a recession
//!   direction with `w.d = 0` has `Nd >= 0` and `1^T Nd = 0`, hence
//!   `Nd = 0`), so the integer optimum is the first c = 0, 1, 2, ...
//!   whose slice contains an integer point; d = 0/1 by interval
//!   endpoints, d = 2 by the exact lattice-line interval test,
//!   d = 3 by the 78 edge crossings (the per-level s1 extent) plus
//!   one residue class of s1 and a 1D lattice interval per s1; the
//!   degenerate d = 2 case where the two kernel rows are proportional
//!   (the polytope contains a line, no vertices) is reduced to 1D on
//!   `u = s1 + (p/q) s2`, which ranges over `(1/q) Z`;
//! - a component with nullity > 3 (never on the real input, where the
//!   per-component nullity is at most 3) falls back to an exact DP
//!   over the target lattice.

// The part-2 algebra reads best with mathematical names (P, V, N, D...).
#![allow(non_snake_case)]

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

// ---------------------------------------------------------------- part 2

/// Machine after the reduction cascade. Buttons are masks over the
/// kept counters (m <= 10); counter targets may be negative (residue
/// the cascade still owes to a button).
struct Reduced2 {
    buttons: [u32; 13],
    n: usize,
    m: usize,
    targets: [i64; 10],
}

/// Merge counters with identical button-covers (equal covers with
/// unequal targets is infeasible; an uncovered counter must be 0),
/// drop and de-duplicate buttons that touch no kept counter.
fn merge_counters(buttons: &[u32], tv: &[i64; 10], m: usize) -> Option<Reduced2> {
    let mut cover: [u32; 10] = [0; 10];
    for (b, &btn) in buttons.iter().enumerate() {
        let mut x = btn;
        while x != 0 {
            let c = x.trailing_zeros() as usize;
            cover[c] |= 1u32 << b;
            x &= x - 1;
        }
    }
    let mut map: [i16; 10] = [-1; 10];
    let mut kept_cover = [0u32; 10];
    let mut t2 = [0i64; 10];
    let mut m2 = 0usize;
    for c in 0..m {
        let cov = cover[c];
        if cov == 0 {
            if tv[c] != 0 {
                return None; // unreachable positive target
            }
            continue;
        }
        let mut found = false;
        for k in 0..m2 {
            if kept_cover[k] == cov {
                if t2[k] != tv[c] {
                    return None; // equal covers, unequal targets
                }
                map[c] = k as i16;
                found = true;
                break;
            }
        }
        if !found {
            map[c] = m2 as i16;
            kept_cover[m2] = cov;
            t2[m2] = tv[c];
            m2 += 1;
        }
    }
    let mut nb = [0u32; 13];
    let mut n2 = 0usize;
    for &btn in buttons {
        let mut r = 0u32;
        let mut x = btn;
        while x != 0 {
            let c = x.trailing_zeros() as usize;
            let k = map[c];
            if k >= 0 {
                r |= 1u32 << k;
            }
            x &= x - 1;
        }
        if r != 0 && !nb[..n2].contains(&r) {
            nb[n2] = r;
            n2 += 1;
        }
    }
    Some(Reduced2 {
        buttons: nb,
        n: n2,
        m: m2,
        targets: t2,
    })
}

/// Forcing fixed point: a counter covered by exactly one button with a
/// positive residue forces that button's value (the counter's residue
/// is paid and subtracted from the button's other counters). Returns
/// the forced cost.
fn cascade(buttons: &[u32], tv: &mut [i64; 10], m: usize) -> i64 {
    let mut cover: [u32; 10] = [0; 10];
    for (b, &btn) in buttons.iter().enumerate() {
        let mut x = btn;
        while x != 0 {
            let c = x.trailing_zeros() as usize;
            cover[c] |= 1u32 << b;
            x &= x - 1;
        }
    }
    let mut forced = 0i64;
    for _ in 0..m {
        let Some(c) = (0..m).find(|&c| tv[c] > 0 && cover[c].count_ones() == 1) else {
            break;
        };
        let b = cover[c].trailing_zeros() as usize;
        let x = tv[c];
        forced += x;
        let mut bt = buttons[b];
        while bt != 0 {
            let c2 = bt.trailing_zeros() as usize;
            tv[c2] -= x;
            bt &= bt - 1;
        }
        tv[c] = 0;
    }
    forced
}

/// Part 2 for one machine: min sum x_b s.t. each counter i reaches
/// exactly t_i, x_b >= 0. Returns `(cost, 0)`.
fn solve_machine(buttons: &[u32], targets: &[u32]) -> Option<(u32, u64)> {
    let m0 = targets.len();
    if buttons.len() > 13 || m0 > 10 {
        return None;
    }
    let mut tv = [0i64; 10];
    for (i, &t) in targets.iter().enumerate() {
        tv[i] = t as i64;
    }
    let mut r = merge_counters(buttons, &tv, m0)?;
    let forced = cascade(&r.buttons, &mut r.targets, r.m);
    let r = merge_counters(&r.buttons, &r.targets, r.m)?;
    if r.m == 0 {
        return Some((forced as u32, 0));
    }
    let total = solve_components(&r, forced)?;
    Some((total as u32, 0))
}

/// Sum of the per-component optima over the (buttons, counters)
/// connected components, plus the forced cost.
fn solve_components(r: &Reduced2, forced: i64) -> Option<i64> {
    let total_n = r.n + r.m;
    let mut seen = [false; 23];
    let mut total = forced;
    for s in 0..total_n {
        if seen[s] {
            continue;
        }
        let mut comp = [false; 23];
        let mut stack = [0usize; 23];
        let mut sp = 0usize;
        // Nodes are marked when pushed, so each is pushed at most once
        // and the stack never exceeds total_n entries.
        comp[s] = true;
        seen[s] = true;
        stack[sp] = s;
        sp += 1;
        while sp > 0 {
            sp -= 1;
            let u = stack[sp];
            if u < r.n {
                let mut x = r.buttons[u];
                while x != 0 {
                    let c = x.trailing_zeros() as usize;
                    let v = c + r.n;
                    if !seen[v] {
                        seen[v] = true;
                        comp[v] = true;
                        stack[sp] = v;
                        sp += 1;
                    }
                    x &= x - 1;
                }
            } else {
                let c = u - r.n;
                for b in 0..r.n {
                    if (r.buttons[b] >> c) & 1 != 0 && !seen[b] {
                        seen[b] = true;
                        comp[b] = true;
                        stack[sp] = b;
                        sp += 1;
                    }
                }
            }
        }
        let mut cb = [0usize; 13];
        let mut nb = 0usize;
        let mut cc = [0usize; 10];
        let mut nc = 0usize;
        for u in 0..total_n {
            if comp[u] {
                if u < r.n {
                    cb[nb] = u;
                    nb += 1;
                } else {
                    cc[nc] = u - r.n;
                    nc += 1;
                }
            }
        }
        total += solve_component(r, &cb, &cc, nb, nc)?;
    }
    Some(total)
}

/// Exact optimum of one component: min sum x_b s.t. A x = t, x >= 0,
/// over the component's buttons (cb) and counters (cc).
fn solve_component(r: &Reduced2, cb: &[usize], cc: &[usize], nb: usize, nc: usize) -> Option<i64> {
    // A: per counter, a mask over the component's buttons.
    let mut a = [0u32; 10];
    for (i, &c) in cc.iter().enumerate().take(nc) {
        let mut m = 0u32;
        for (b, &btn) in cb.iter().enumerate().take(nb) {
            if (r.buttons[btn] >> c) & 1 != 0 {
                m |= 1u32 << b;
            }
        }
        a[i] = m;
    }
    let mut t = [0i64; 10];
    for (i, &c) in cc.iter().enumerate().take(nc) {
        t[i] = r.targets[c];
    }

    let (P, V, d) = rref(&a, &t, nc, nb)?;

    // High-nullity fallback (never on the real input, where the
    // per-component nullity is at most 3).
    if d > 3 {
        return dp_component(&a, &t, nc, nb);
    }

    // D = lcm of all denominators (small: products of small pivots).
    let mut D = 1i64;
    for b in 0..nb {
        D = lcm(D, P[b].d as i64);
    }
    for j in 0..d {
        for b in 0..nb {
            D = lcm(D, V[j][b].d as i64);
        }
    }
    let mut Pp = [0i64; 13];
    for b in 0..nb {
        Pp[b] = (P[b].n * (D as i128 / P[b].d)) as i64;
    }
    let mut Vp = [[0i64; 13]; 3];
    for j in 0..d {
        for b in 0..nb {
            Vp[j][b] = (V[j][b].n * (D as i128 / V[j][b].d)) as i64;
        }
    }

    if d == 0 {
        for b in 0..nb {
            if Pp[b] < 0 || Pp[b].rem_euclid(D) != 0 {
                return None;
            }
        }
        let sum: i64 = (0..nb).map(|b| Pp[b]).sum();
        return Some(sum / D);
    }

    // Integrality congruences, one per button: V'[b].z == -P'[b] (mod D).
    let mut rows = [[0i64; 3]; 13];
    for b in 0..nb {
        for j in 0..d {
            rows[b][j] = Vp[j][b];
        }
    }
    let mut rhs = [0i64; 13];
    for b in 0..nb {
        rhs[b] = (-Pp[b]).rem_euclid(D);
    }
    let (z0, basis, rank) = solve_congr(&rows, &rhs, nb, D, d)?;

    // x0 = P + V z0 (integer), N = V . basis (integer); the
    // congruences guarantee both divisions are exact.
    let mut x0 = [0i64; 13];
    for b in 0..nb {
        let mut num = Pp[b] as i128;
        for j in 0..d {
            num += Vp[j][b] as i128 * z0[j] as i128;
        }
        debug_assert_eq!(num % D as i128, 0);
        x0[b] = (num / D as i128) as i64;
    }
    let mut N = [[0i64; 13]; 3];
    for l in 0..rank {
        for b in 0..nb {
            let mut num = 0i128;
            for j in 0..d {
                num += Vp[j][b] as i128 * basis[l][j] as i128;
            }
            debug_assert_eq!(num % D as i128, 0);
            N[l][b] = (num / D as i128) as i64;
        }
    }
    let w0: i64 = (0..nb).map(|b| x0[b]).sum();
    let mut w = [0i64; 3];
    for l in 0..rank {
        w[l] = (0..nb).map(|b| N[l][b]).sum();
    }
    if std::env::var("D10DBG").is_ok() {
        eprintln!("COMP nb={} nc={} d={} rank={} w0={}", nb, nc, d, rank, w0);
        eprintln!("w={:?}", w);
        for l in 0..rank {
            eprintln!("N[{}]: {:?}", l, &N[l][..nb]);
        }
        eprintln!("x0: {:?}", &x0[..nb]);
    }
    let res = minimize(w0, &w, &N, &x0, nb, rank);
    if std::env::var("D10DBG").is_ok() {
        eprintln!("MIN r={} -> {:?}", rank, res);
    }
    res
}

/// Exact DP over the target lattice: min presses to reach t from 0,
/// adding one button at a time. Exact and exponential only in the
/// product of the targets (tiny for the components that reach here).
fn dp_component(a: &[u32; 10], t: &[i64; 10], nc: usize, nb: usize) -> Option<i64> {
    let mut dims = [1usize; 10];
    for i in 0..nc {
        if t[i] < 0 {
            return None; // A x = t with x >= 0 needs t >= 0
        }
        dims[i] = t[i] as usize + 1;
    }
    let mut flat = [1usize; 11];
    for i in (0..nc).rev() {
        flat[i] = flat[i + 1] * dims[i];
    }
    let total = flat[0];
    if total > 1 << 20 {
        return None; // unreachable on the real input (nullity <= 3 there)
    }
    // Button columns over the component counters.
    let mut col = [0u32; 13];
    for (i, &am) in a.iter().enumerate().take(nc) {
        let mut x = am;
        while x != 0 {
            let b = x.trailing_zeros() as usize;
            col[b] |= 1u32 << i;
            x &= x - 1;
        }
    }
    let INF = u32::MAX / 4;
    let mut dp = vec![INF; total];
    dp[0] = 0;
    // Every transition strictly increases the flat index, so a single
    // ascending pass is a valid topological order.
    for v in 0..total {
        let cur = dp[v];
        if cur == INF {
            continue;
        }
        for b in 0..nb {
            let mut digits = [0i64; 10];
            let mut rem = v;
            for i in 0..nc {
                digits[i] = (rem / flat[i + 1]) as i64;
                rem %= flat[i + 1];
            }
            let mut x = col[b];
            let mut add = 0usize;
            let mut ok = true;
            while x != 0 {
                let c = x.trailing_zeros() as usize;
                if digits[c] + 1 > t[c] {
                    ok = false;
                    break;
                }
                add += flat[c + 1];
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
    let mut idx = 0usize;
    for i in 0..nc {
        idx += t[i] as usize * flat[i + 1];
    }
    if dp[idx] == INF {
        None
    } else {
        Some(dp[idx] as i64)
    }
}

/// Gauss-Jordan over Q on `A x = t` (nc rows, nb columns). Returns
/// `(P, V, d)`: the general solution is `x = P + V z`, d = nb - rank.
/// None = inconsistent. V is sized for d up to 13 (the caller uses
/// the DP fallback before touching V when d > 3).
fn rref(a: &[u32; 10], t: &[i64; 10], nc: usize, nb: usize) -> Option<([Rat; 13], [[Rat; 13]; 13], usize)> {
    let mut M = [[Rat::zero(); 14]; 10];
    for i in 0..nc {
        for b in 0..nb {
            M[i][b] = if a[i] >> b & 1 != 0 { Rat::one() } else { Rat::zero() };
        }
        M[i][nb] = Rat::from_i(t[i]);
    }
    let mut piv = [0usize; 10];
    let mut rk = 0usize;
    for c in 0..nb {
        if rk == nc {
            break;
        }
        let mut p = None;
        for i in rk..nc {
            if M[i][c] != Rat::zero() {
                p = Some(i);
                break;
            }
        }
        let Some(p) = p else {
            continue
        };
        M.swap(rk, p);
        let pv = M[rk][c];
        for j in c..=nb {
            M[rk][j] = M[rk][j] / pv;
            M[rk][j].reduce();
        }
        for i in 0..nc {
            if i != rk && M[i][c] != Rat::zero() {
                let f = M[i][c];
                for j in c..=nb {
                    M[i][j] = M[i][j] - f * M[rk][j];
                    M[i][j].reduce();
                }
            }
        }
        piv[rk] = c;
        rk += 1;
    }
    for i in rk..nc {
        if M[i][nb] != Rat::zero() {
            return None;
        }
    }
    let mut free = [0usize; 13];
    let mut d = 0usize;
    for c in 0..nb {
        let is_piv = (0..rk).any(|i| piv[i] == c);
        if !is_piv {
            free[d] = c;
            d += 1;
        }
    }
    let mut P = [Rat::zero(); 13];
    let mut V = [[Rat::zero(); 13]; 13];
    for (i, &c) in piv.iter().take(rk).enumerate() {
        P[c] = M[i][nb];
        for (j, &f) in free.iter().take(d).enumerate() {
            V[j][c] = -M[i][f];
        }
    }
    for (j, &f) in free.iter().take(d).enumerate() {
        V[j][f] = Rat::one();
    }
    Some((P, V, d))
}

/// Minimize w0 + w.s over `{s in Z^r : x0 + N s >= 0}`.
fn minimize(
    w0: i64,
    w: &[i64; 3],
    N: &[[i64; 13]; 3],
    x0: &[i64; 13],
    n2: usize,
    r: usize,
) -> Option<i64> {
    if r == 0 {
        return if (0..n2).any(|b| x0[b] < 0) { None } else { Some(w0) };
    }
    if r == 1 {
        let (lo, hi) = interval(x0, &N[0], n2)?;
        let s = if w[0] >= 0 { lo.ceil() } else { hi.floor() };
        if Rat::from_i(s) < lo || Rat::from_i(s) > hi {
            return None;
        }
        return Some(w0 + w[0] * s);
    }
    if r == 2 {
        // Degenerate: the two kernel rows proportional, the polytope
        // contains a line and has no vertices. Then w[1] = (p/q) w[0]
        // for the same (p/q), the cost depends only on
        // u = s1 + (p/q) s2, and u ranges over (1/q) Z.
        let mut prop = true;
        'outer: for i in 0..n2 {
            for j in i + 1..n2 {
                if N[0][i] * N[1][j] != N[1][i] * N[0][j] {
                    prop = false;
                    break 'outer;
                }
            }
        }
        if prop {
            let b = (0..n2).find(|&b| N[0][b] != 0).unwrap();
            let g = gcd64(N[0][b].abs(), N[1][b].abs());
            return line_opt(x0, &N[0], n2, w[0], (N[0][b] / g).abs()).map(|c| w0 + c);
        }
        return level_sweep2(w0, w[0], w[1], &N[0], &N[1], x0, n2);
    }
    level_sweep3(w0, w, N, x0, n2)
}

/// The 1D interval `{s : xv[b] + s*Nv[b] >= 0 for all b}`.
#[inline]
fn interval(xv: &[i64; 13], Nv: &[i64; 13], n2: usize) -> Option<(Rat, Rat)> {
    let mut lo = Rat::new(-RAT_BIG, 1);
    let mut hi = Rat::new(RAT_BIG, 1);
    for b in 0..n2 {
        let a = Nv[b];
        if a == 0 {
            if xv[b] < 0 {
                return None;
            }
            continue;
        }
        let bound = Rat::new(-(xv[b] as i128), a as i128);
        if a > 0 {
            if bound > lo {
                lo = bound;
            }
        } else if bound < hi {
            hi = bound;
        }
    }
    if lo > hi {
        None
    } else {
        Some((lo, hi))
    }
}

// (level_sweep2 / level_sweep3 below replace the old slice1/sweep2
// range sweeps: they sweep cost levels instead of the s-range, which
// is tiny on this input and does not depend on the wide s2/s3
// section ranges the old sweeps had to cover.)

/// Min of `wrow * u` over `{u in (1/q) Z : xv[b] + u*Nv[b] >= 0}`.
#[inline]
fn line_opt(xv: &[i64; 13], Nv: &[i64; 13], n2: usize, wrow: i64, q: i64) -> Option<i64> {
    let (lo, hi) = interval(xv, Nv, n2)?;
    let q12 = q as i128;
    let k = if wrow >= 0 {
        ceil_div(q12 * lo.n, lo.d)
    } else {
        floor_div(q12 * hi.n, hi.d)
    };
    if wrow >= 0 {
        if k * hi.d > q12 * hi.n {
            return None;
        }
    } else if k * lo.d < q12 * lo.n {
        return None;
    }
    let cost = (wrow as i128) * k / q12;
    debug_assert_eq!(cost * q12, (wrow as i128) * k);
    Some(cost as i64)
}

// --------------------------------------------------- cost-level sweeps
//
// The cost of a feasible s is `c = w0 + w.s = 1^T x >= 0`. The level
// slice `{s : w.s = c - w0} intersect P` is bounded: a recession
// direction with `w.d = 0` would give `Nd >= 0` and `sum(Nd) = 0`,
// hence `Nd = 0`, impossible for independent N rows. So the integer
// optimum is the first c = 0, 1, 2, ... whose slice contains an
// integer point. The slice test is exact integer arithmetic; the
// lattice of integer points of the cost line `w1 s2 + w2 s3 = R` is
// `p0 + t*(w2/g, -w1/g)`, `g = gcd(w1, w2)`, `w1 u + w2 v = g`.

/// `a * inv == 1 (mod m)`, `m >= 1`, `gcd(a, m) == 1`; result in [0, m).
#[inline]
fn modinv(a: i64, m: i64) -> i64 {
    if m == 1 {
        return 0;
    }
    let (_, x, _) = egcd(a, m);
    ((x % m) + m) % m
}

/// Ceil/floor of `a/b` for `b != 0` (Rust `/` truncates toward 0).
#[inline]
fn ceil_div_s(a: i128, b: i128) -> i128 {
    let q = a / b;
    if a % b != 0 && (a > 0) == (b > 0) {
        q + 1
    } else {
        q
    }
}
#[inline]
fn floor_div_s(a: i128, b: i128) -> i128 {
    let q = a / b;
    if a % b != 0 && (a < 0) != (b < 0) {
        q - 1
    } else {
        q
    }
}

/// Compare/max/min rationals with positive denominators.
#[inline]
fn rat_max(l: Option<(i128, i128)>, n: i128, d: i128) -> Option<(i128, i128)> {
    match l {
        Some((m, md)) if n * md > m * d => Some((n, d)),
        o => o,
    }
}
#[inline]
fn rat_min(h: Option<(i128, i128)>, n: i128, d: i128) -> Option<(i128, i128)> {
    match h {
        Some((m, md)) if n * md < m * d => Some((n, d)),
        o => o,
    }
}

/// Is `{s2, s3 in Z^2 : C0[b]*s2 + C1[b]*s3 >= rhs[b] for all b}`
/// nonempty? Proportional rows reduce to 1D on `u = s2 + (p/q) s3`
/// over `(1/q) Z`; otherwise a sweep of the s2 vertex range with the
/// exact s3 interval.
fn slice2_int_feasible(C0: &[i64; 13], C1: &[i64; 13], rhs: &[i128; 13], n2: usize) -> bool {
    if std::env::var("D10DBG").is_ok() {
        eprintln!("SLICE2-enter n2={}", n2);
    }
    let mut prop = true;
    'outer: for i in 0..n2 {
        for j in i + 1..n2 {
            if C0[i] * C1[j] != C1[i] * C0[j] {
                prop = false;
                break 'outer;
            }
        }
    }
    if prop {
        let b = (0..n2).find(|&b| C0[b] != 0);
        let Some(b) = b else {
            return (0..n2).all(|b| rhs[b] <= 0);
        };
        let g = gcd64(C0[b].abs(), C1[b].abs());
        let q = (C0[b] / g).abs() as i128;
        let mut lo: Option<(i128, i128)> = None;
        let mut hi: Option<(i128, i128)> = None;
        for b in 0..n2 {
            let c0 = C0[b] as i128;
            if c0 == 0 {
                if rhs[b] > 0 {
                    return false;
                }
                continue;
            }
            if c0 > 0 {
                lo = rat_max(lo, rhs[b], c0); // u >= rhs/c0
            } else {
                hi = rat_min(hi, -rhs[b], -c0); // u <= rhs/c0
            }
        }
        // u = k/q in [lo, hi]
        return match (lo, hi) {
            (Some((ln, ld)), Some((hn, hd))) => {
                ceil_div_s(ln * q, ld) <= floor_div_s(hn * q, hd)
            }
            (Some(_), None) | (None, Some(_)) => true,
            (None, None) => true,
        };
    }
    // s2 vertex range (all pair vertices: a safe superset of the true
    // s2 range), then the exact s3 interval per s2.
    let mut lo: Option<(i128, i128)> = None;
    let mut hi: Option<(i128, i128)> = None;
    for i in 0..n2 {
        for j in i + 1..n2 {
            let det = C0[i] * C1[j] - C1[i] * C0[j];
            if det == 0 {
                continue;
            }
            let n = rhs[i] * (C1[j] as i128) - (C1[i] as i128) * rhs[j];
            let (n, d) = if det > 0 {
                (n, det as i128)
            } else {
                (-n, -(det as i128))
            };
            lo = rat_min(lo, n, d);
            hi = rat_max(hi, n, d);
        }
    }
    let (Some(lo), Some(hi)) = (lo, hi) else {
        return false; // no pair vertex: the polyhedron is empty or a line
    };
    if rat_cmp2(lo.0, lo.1, hi.0, hi.1) > 0 {
        return false;
    }
    let lo2 = ceil_div_s(lo.0, lo.1);
    let hi2 = floor_div_s(hi.0, hi.1);
    if std::env::var("D10DBG").is_ok() {
        eprintln!("SLICE2 lo2={} hi2={}", lo2, hi2);
    }
    let mut s2 = lo2;
    while s2 <= hi2 {
        let mut lo3: Option<i128> = None;
        let mut hi3: Option<i128> = None;
        let mut bad = false;
        for b in 0..n2 {
            let r = rhs[b] - (C0[b] as i128) * s2;
            let c1 = C1[b] as i128;
            if c1 == 0 {
                // 0*s3 >= r: infeasible iff r > 0.
                if r > 0 {
                    bad = true;
                    break;
                }
            } else if c1 > 0 {
                let v = ceil_div_s(r, c1);
                lo3 = Some(lo3.map_or(v, |m| m.max(v)));
            } else {
                let v = floor_div_s(r, c1);
                hi3 = Some(hi3.map_or(v, |m| m.min(v)));
            }
        }
        if !bad {
            let ok = match (lo3, hi3) {
                (Some(l), Some(h)) => l <= h,
                _ => true,
            };
            if ok {
                return true;
            }
        }
        s2 += 1;
    }
    false
}

#[inline]
fn rat_cmp2(n1: i128, d1: i128, n2: i128, d2: i128) -> i32 {
    (n1 * d2).cmp(&(n2 * d1)) as i32
}

/// Min of `w0 + w1*s2 + w2*s3` over `{s : x0 + s2*N0 + s3*N1 >= 0}`
/// (r = 2, independent rows) by cost-level sweep.
fn level_sweep2(
    w0: i64,
    w1: i64,
    w2: i64,
    N0: &[i64; 13],
    N1: &[i64; 13],
    x0: &[i64; 13],
    n2: usize,
) -> Option<i64> {
    let (g, u, v) = egcd(w1, w2);
    if g == 0 {
        // Cost is the constant w0.
        let mut rhs = [0i128; 13];
        for b in 0..n2 {
            rhs[b] = -(x0[b] as i128);
        }
        if std::env::var("D10DBG").is_ok() {
            eprintln!("LS2 g==0 C0={:?} C1={:?} rhs={:?}", &N0[..n2], &N1[..n2], &rhs[..n2]);
        }
        return if slice2_int_feasible(N0, N1, &rhs, n2) { Some(w0) } else { None };
    }
    let (w1, w2) = (w1 as i128, w2 as i128);
    let g = g as i128;
    let mut a = [0i128; 13];
    let mut m = [0i128; 13];
    for b in 0..n2 {
        a[b] = ((N0[b] as i128) * w2 - (N1[b] as i128) * w1) / g;
        m[b] = (N0[b] as i128) * (u as i128) + (N1[b] as i128) * (v as i128);
    }
    // Sweep bound. P (a 2D polyhedron) is always unbounded, so the
    // max vertex cost is not an upper bound on OPT; the sweep is a
    // proof of infeasibility when it exhausts, so use a fixed
    // proximity cap: any feasible integer point, if one exists, has
    // |s_i| <= |N^-1|_max * max|x0| + n(2n+1) * max|det2|, which is
    // far below this (the real optimum, when it exists, is found
    // long before).
    let cmax = 5_000_000i128;
    let mut c = 0i128;
    while c <= cmax {
        let r = c - (w0 as i128);
        if r % g == 0 {
            let rr = r / g;
            let mut lo: Option<i128> = None;
            let mut hi: Option<i128> = None;
            let mut infeas = false;
            for b in 0..n2 {
                let rhs = -(x0[b] as i128) - rr * m[b];
                let ab = a[b];
                if ab > 0 {
                    let cv = ceil_div_s(rhs, ab);
                    lo = Some(lo.map_or(cv, |v| v.max(cv)));
                } else if ab < 0 {
                    let cv = floor_div_s(rhs, ab);
                    hi = Some(hi.map_or(cv, |v| v.min(cv)));
                } else if rhs > 0 {
                    infeas = true;
                    break;
                }
            }
            if !infeas {
                let ok = match (lo, hi) {
                    (Some(l), Some(h)) => l <= h,
                    _ => true,
                };
                if ok {
                    return Some(c as i64);
                }
            }
        }
        c += 1;
    }
    None
}

/// The vertex where facets i, j, k are active, as
/// `(s1n, s2n, s3n, det)` with `det > 0` and the vertex
/// `(s1n, s2n, s3n)/det` (Cramer on the 3x3 of the facet rows), or
/// `None` if the three facet normals are linearly dependent.
fn vertex3(
    N: &[[i64; 13]; 3],
    x0: &[i64; 13],
    i: usize,
    j: usize,
    k: usize,
) -> Option<(i128, i128, i128, i128)> {
    let a1 = N[0][i] as i128;
    let a2 = N[1][i] as i128;
    let a3 = N[2][i] as i128;
    let b1 = N[0][j] as i128;
    let b2 = N[1][j] as i128;
    let b3 = N[2][j] as i128;
    let c1 = N[0][k] as i128;
    let c2 = N[1][k] as i128;
    let c3 = N[2][k] as i128;
    let det = a1 * (b2 * c3 - b3 * c2)
        - a2 * (b1 * c3 - b3 * c1)
        + a3 * (b1 * c2 - b2 * c1);
    if det == 0 {
        return None;
    }
    let (det, a1, a2, a3, b1, b2, b3, c1, c2, c3) = if det > 0 {
        (det, a1, a2, a3, b1, b2, b3, c1, c2, c3)
    } else {
        (-det, -a1, -a2, -a3, -b1, -b2, -b3, -c1, -c2, -c3)
    };
    let rq = -(x0[i] as i128);
    let rr = -(x0[j] as i128);
    let rs = -(x0[k] as i128);
    let s1n = rq * (b2 * c3 - b3 * c2) - a2 * (rr * c3 - rs * b3) + a3 * (rr * c2 - rs * b2);
    let xi = x0[i] as i128;
    let xj = x0[j] as i128;
    let xk = x0[k] as i128;
    let s2n = xi * (b1 * c3 - b3 * c1) - xj * (a1 * c3 - a3 * c1) + xk * (a1 * b3 - a3 * b1);
    let s3n = -xi * (b1 * c2 - b2 * c1) + xj * (a1 * c2 - a2 * c1) - xk * (a1 * b2 - a2 * b1);
    Some((s1n, s2n, s3n, det))
}

/// Is the vertex `(s1n, s2n, s3n)/det` (`det > 0`) feasible, i.e.
/// `x0[b] + N s >= 0` for all `b < n2`?
#[inline]
fn vertex3_feasible(
    N: &[[i64; 13]; 3],
    x0: &[i64; 13],
    n2: usize,
    s1n: i128,
    s2n: i128,
    s3n: i128,
    det: i128,
) -> bool {
    for b in 0..n2 {
        if x0[b] as i128 * det
            + N[0][b] as i128 * s1n
            + N[1][b] as i128 * s2n
            + N[2][b] as i128 * s3n
            < 0
        {
            return false;
        }
    }
    true
}

/// A precomputed edge of the r = 3 polytope for the per-level s1
/// extent: the cost interval where the cost plane crosses the edge,
/// and s1 at the crossing, `s1(c) = (p*c + q)/den`.
struct LEdge {
    clo: i128,
    cld: i128,
    chi: i128,
    chd: i128,
    p: i128,
    q: i128,
    den: i128,
    /// Cost-parallel edge (w.d = 0): active at the single cost
    /// `clo/cld`, contributing the s1 range `[plo/pd, phi/phd]`.
    par: bool,
    plo: i128,
    pd: i128,
    phi: i128,
    phd: i128,
}

/// Min of `w0 + w.s` over `{s in Z^3 : x0 + N s >= 0}` (r = 3) by
/// cost-level sweep; the per-level s1 extent comes from the 78 edge
/// crossings, each candidate s1 (one residue class mod
/// `gcd(w2, w3)/gcd(w1, gcd(w2, w3))`) is a 1D lattice-interval test.
fn level_sweep3(
    w0: i64,
    w: &[i64; 3],
    N: &[[i64; 13]; 3],
    x0: &[i64; 13],
    n2: usize,
) -> Option<i64> {
    if w[1] == 0 && w[2] == 0 {
        return level_sweep3_axis(w0, w[0], N, x0, n2);
    }
    let (w1, w2, w3) = (w[0] as i128, w[1] as i128, w[2] as i128);
    let (g, u, v) = egcd(w[1], w[2]);
    let g = g as i128;
    // Lattice of the (s2, s3) cost line w2*s2 + w3*s3 = R:
    // (R/g)*(u, v) + t*(w3/g, -w2/g), w2*u + w3*v = g.
    let mut a = [0i128; 13];
    let mut m = [0i128; 13];
    for b in 0..n2 {
        a[b] = ((N[1][b] as i128) * w3 - (N[2][b] as i128) * w2) / g;
        m[b] = (N[1][b] as i128) * (u as i128) + (N[2][b] as i128) * (v as i128);
    }
    // Edge structure.
    let mut edges: Vec<LEdge> = Vec::new();
    let mut unbounded = false; // some edge segment is a ray: P unbounded
    for i in 0..n2 {
        for j in i + 1..n2 {
            let di = N[0][i] as i128;
            let ei = N[1][i] as i128;
            let fi = N[2][i] as i128;
            let dj = N[0][j] as i128;
            let ej = N[1][j] as i128;
            let fj = N[2][j] as i128;
            let dx = ei * fj - fi * ej;
            let dy = fi * dj - di * fj;
            let dz = di * ej - ei * dj;
            if dx == 0 && dy == 0 && dz == 0 {
                continue; // parallel facets: no edge
            }
            let den = dx * dx + dy * dy + dz * dz; // |d|^2
            // v0 = (ci*nj - cj*ni) x d / den, ci = -x0[i]
            let ci = -(x0[i] as i128);
            let cj = -(x0[j] as i128);
            let ax = ci * dj - cj * di;
            let ay = ci * ej - cj * ei;
            let az = ci * fj - cj * fi;
            let vx = ay * dz - az * dy;
            let vy = az * dx - ax * dz;
            let vz = ax * dy - ay * dx;
            let wvx = w1 * vx + w2 * vy + w3 * vz; // w . num_v0
            let wdx = w1 * dx + w2 * dy + w3 * dz; // w . d
            // Feasible lambda range of the edge, from the other facets.
            let mut llo: Option<(i128, i128)> = None;
            let mut lhi: Option<(i128, i128)> = None;
            let mut empty = false;
            for k in 0..n2 {
                if k == i || k == j {
                    continue;
                }
                let kd = (N[0][k] as i128) * dx + (N[1][k] as i128) * dy + (N[2][k] as i128) * dz;
                let nk0 =
                    (N[0][k] as i128) * vx + (N[1][k] as i128) * vy + (N[2][k] as i128) * vz;
                let rhs = (-(x0[k] as i128)) * den - nk0; // lambda*kd*den >= rhs
                if kd == 0 {
                    if rhs < 0 {
                        empty = true;
                        break;
                    }
                    continue;
                }
                let dden = kd * den;
                if dden > 0 {
                    llo = rat_max(llo, rhs, dden);
                } else {
                    lhi = rat_min(lhi, -rhs, -dden);
                }
            }
            if empty {
                continue;
            }
            if let (Some((ln, ld)), Some((hn, hd))) = (llo, lhi) {
                if rat_cmp2(ln, ld, hn, hd) > 0 {
                    continue;
                }
            }
            // c(lambda) = (wvx + lambda*wdx*den)/den.
            let c_at = |lam: Option<(i128, i128)>| -> Option<(i128, i128)> {
                let (ln, ld) = lam?;
                Some((wvx * ld + ln * wdx * den, ld * den))
            };
            let e = if wdx == 0 {
                // Cost-parallel edge: the whole segment sits on one
                // level; store its s1 extent. The segment is bounded
                // (an unbounded one would give P a recession
                // direction d with w.d = 0, hence Nd = 0 and d = 0).
                if llo.is_none() || lhi.is_none() {
                    continue;
                }
                let clo = c_at(llo).unwrap();
                let s1_at = |lam: Option<(i128, i128)>| -> Option<(i128, i128)> {
                    let (ln, ld) = lam?;
                    Some((vx * ld + ln * dx * den, ld * den))
                };
                let a1 = s1_at(llo).unwrap();
                let a2 = s1_at(lhi).unwrap();
                let (plo, pd, phi, phd) = if rat_cmp2(a1.0, a1.1, a2.0, a2.1) <= 0 {
                    (a1.0, a1.1, a2.0, a2.1)
                } else {
                    (a2.0, a2.1, a1.0, a1.1)
                };
                LEdge {
                    clo: clo.0,
                    cld: clo.1,
                    chi: clo.0,
                    chd: clo.1,
                    p: 0,
                    q: 0,
                    den: 1,
                    par: true,
                    plo,
                    pd,
                    phi,
                    phd,
                }
            } else {
                // Cost at the lambda ends. An open end means the cost
                // runs to infinity there (stored as (sign, 0)); at
                // lambda -> -inf the sign is -sign(wdx), at
                // lambda -> +inf it is sign(wdx).
                let end = |lam: Option<(i128, i128)>, sign: i128| -> (i128, i128) {
                    match lam {
                        Some(v) => v,
                        None => (sign, 0),
                    }
                };
                let (lo, hi) = if wdx > 0 {
                    (end(llo, -1), end(lhi, 1))
                } else {
                    (end(lhi, -1), end(llo, 1))
                };
                if llo.is_none() || lhi.is_none() {
                    unbounded = true;
                }
                // s1(c) = (dx*den*c + (vx*wdx - dx*wvx)) / (wdx*den)
                let (p, q, den2) = {
                    let p = dx * den;
                    let q = vx * wdx - dx * wvx;
                    let den2 = wdx * den;
                    if den2 > 0 {
                        (p, q, den2)
                    } else {
                        (-p, -q, -den2)
                    }
                };
                LEdge {
                    clo: lo.0,
                    cld: lo.1,
                    chi: hi.0,
                    chd: hi.1,
                    p,
                    q,
                    den: den2,
                    par: false,
                    plo: 0,
                    pd: 1,
                    phi: 0,
                    phd: 1,
                }
            };
            edges.push(e);
        }
    }
    if edges.is_empty() {
        return None; // no edge: the polytope is empty (rank 3 => a point)
    }
    // Upper bound for the sweep. If P is bounded, the max cost over
    // the feasible triple vertices (the LP maximum) is >= OPT. If P
    // is unbounded, the vertex costs alone do not bound OPT, so take
    // the max with a proximity cap: a feasible integer point, if one
    // exists, has |s_i| <= 18*maxN^2*max|x0| + 21*max|det3| (vertex
    // size plus Eisenbrand-Weismantel proximity 3*(2*3+1)*Delta),
    // hence cost far below the cap. Feasible components hit OPT
    // long before either bound; the cap only terminates the
    // infeasible sweep.
    let mut nm = 1i128;
    for row in N.iter() {
        for &v in row.iter() {
            nm = nm.max(v.abs() as i128);
        }
    }
    let mut x0m = 0i128;
    for b in 0..n2 {
        x0m = x0m.max(x0[b].abs() as i128);
    }
    let mut cn: i128 = 0;
    let mut cd: i128 = 1;
    let mut have = false;
    let mut det3max = 1i128;
    for i in 0..n2 {
        for j in i + 1..n2 {
            for k in j + 1..n2 {
                let Some((s1n, s2n, s3n, det)) = vertex3(N, x0, i, j, k) else {
                    continue;
                };
                det3max = det3max.max(det);
                if !vertex3_feasible(N, x0, n2, s1n, s2n, s3n, det) {
                    continue;
                }
                // Vertex cost = (w0*det + w1*s1n + w2*s2n + w3*s3n)/det.
                let costn = (w0 as i128) * det + w1 * s1n + w2 * s2n + w3 * s3n;
                if !have || costn * cd > cn * det {
                    cn = costn;
                    cd = det;
                    have = true;
                }
            }
        }
    }
    if !have {
        return None; // no feasible vertex: the polytope is empty
    }
    let cmax = if unbounded {
        let cap = (w0 as i128).unsigned_abs() as i128
            + (w1.abs() + w2.abs() + w3.abs())
                * (2 * 18 * nm * nm * x0m + 42 * det3max);
        floor_div_s(cn, cd).max(cap)
    } else {
        floor_div_s(cn, cd)
    };
    let g1 = gcd64(w[0].abs(), g as i64) as i128;
    let step = g / g1;
    let mut c = 0i128;
    while c <= cmax {
        let r = c - (w0 as i128);
        if r.rem_euclid(g1) == 0 {
            // s1 residue class: w1*s1 == r (mod g), step = g/g1.
            // s1 extent of the slice: min/max of the s1 of its
            // vertices (one crossing per active edge; a cost-parallel
            // edge at its level contributes its whole s1 range).
            let mut slo: Option<(i128, i128)> = None;
            let mut shi: Option<(i128, i128)> = None;
            for e in &edges {
                let cc = c as i128;
                let active = if e.par {
                    cc * e.cld == e.clo
                } else {
                    cc * e.cld >= e.clo && cc * e.chd <= e.chi
                };
                if !active {
                    continue;
                }
                if e.par {
                    slo = rat_min(slo, e.plo, e.pd);
                    shi = rat_max(shi, e.phi, e.phd);
                } else {
                    let v = (e.p * cc + e.q, e.den);
                    slo = rat_min(slo, v.0, v.1);
                    shi = rat_max(shi, v.0, v.1);
                }
            }
            let (Some(slo), Some(shi)) = (slo, shi) else {
                c += 1;
                continue;
            };
            if rat_cmp2(slo.0, slo.1, shi.0, shi.1) > 0 {
                c += 1;
                continue;
            }
            let s1hi = floor_div_s(shi.0, shi.1);
            let b = (r / g1).rem_euclid(step as i128);
            let s1_0: i128 = if step == 1 {
                0
            } else {
                let inv = modinv((w[0] as i128 / g1) as i64, step as i64) as i128;
                (b * inv) % step as i128
            };
            let mut s1 = ceil_div_s(slo.0, slo.1);
            let d = (s1 - s1_0).rem_euclid(step as i128);
            if d != 0 {
                s1 += step - d;
            }
            while s1 <= s1hi {
                let rr = r - w1 * s1;
                let rg = rr / g;
                let mut lo3: Option<i128> = None;
                let mut hi3: Option<i128> = None;
                let mut infeas = false;
                for b in 0..n2 {
                    let rhs = -(x0[b] as i128) - (N[0][b] as i128) * s1 - rg * m[b];
                    let ab = a[b];
                    if ab > 0 {
                        let cv = ceil_div_s(rhs, ab);
                        lo3 = Some(lo3.map_or(cv, |v| v.max(cv)));
                    } else if ab < 0 {
                        let cv = floor_div_s(rhs, ab);
                        hi3 = Some(hi3.map_or(cv, |v| v.min(v)));
                    } else if rhs > 0 {
                        infeas = true;
                        break;
                    }
                }
                if !infeas {
                    let ok = match (lo3, hi3) {
                        (Some(l), Some(h)) => l <= h,
                        _ => true,
                    };
                    if ok {
                        return Some(c as i64);
                    }
                }
                s1 += step;
            }
        }
        c += 1;
    }
    None
}

/// r = 3 with `w = (w1, 0, 0)`: the level fixes s1 = (c - w0)/w1, so
/// sweep s1 over the true s1 vertex range and test the 2D (s2, s3)
/// slice for an integer point.
fn level_sweep3_axis(
    w0: i64,
    w1: i64,
    N: &[[i64; 13]; 3],
    x0: &[i64; 13],
    n2: usize,
) -> Option<i64> {
    // True s1 range: min/max s1 over the feasible triple vertices.
    // The sweep starts at the minimizing end, and that end of the
    // projection of P on s1 is always finite (a recession direction
    // would have negative cost there, impossible).
    let mut lo: Option<(i128, i128)> = None;
    let mut hi: Option<(i128, i128)> = None;
    for i in 0..n2 {
        for j in i + 1..n2 {
            for k in j + 1..n2 {
                let Some((s1n, s2n, s3n, det)) = vertex3(N, x0, i, j, k) else {
                    continue;
                };
                if !vertex3_feasible(N, x0, n2, s1n, s2n, s3n, det) {
                    continue;
                }
                lo = rat_min(lo, s1n, det);
                hi = rat_max(hi, s1n, det);
            }
        }
    }
    let (Some(lo), Some(hi)) = (lo, hi) else {
        return None;
    };
    if rat_cmp2(lo.0, lo.1, hi.0, hi.1) > 0 {
        return None;
    }
    let lo1 = ceil_div_s(lo.0, lo.1);
    let hi1 = floor_div_s(hi.0, hi.1);
    // Cost = w0 + w1*s1: monotone in s1; sweep from the minimizing end.
    let mut s1 = if w1 >= 0 { lo1 } else { hi1 };
    let dir: i128 = if w1 >= 0 { 1 } else { -1 };
    loop {
        if dir > 0 && s1 > hi1 {
            return None;
        }
        if dir < 0 && s1 < lo1 {
            return None;
        }
        let mut rhs = [0i128; 13];
        for b in 0..n2 {
            rhs[b] = -(x0[b] as i128) - (N[0][b] as i128) * s1;
        }
        if slice2_int_feasible(&N[1], &N[2], &rhs, n2) {
            return Some((w0 as i128 + (w1 as i128) * s1) as i64);
        }
        s1 += dir;
    }
}

// ------------------------------------------------------------ congruences

const RAT_BIG: i128 = 1 << 120;

/// Unreduced exact rational; denominators stay small (products of
/// small pivots), i128 cross-multiplication is exact.
#[derive(Clone, Copy)]
struct Rat {
    n: i128,
    d: i128, // > 0
}

impl Rat {
    #[inline]
    fn zero() -> Self {
        Rat { n: 0, d: 1 }
    }
    #[inline]
    fn one() -> Self {
        Rat { n: 1, d: 1 }
    }
    #[inline]
    fn from_i(v: i64) -> Self {
        Rat { n: v as i128, d: 1 }
    }
    #[inline]
    fn new(n: i128, d: i128) -> Self {
        if d < 0 {
            Rat { n: -n, d: -d }
        } else {
            Rat { n, d }
        }
    }
    #[inline]
    fn ceil(&self) -> i64 {
        if self.n >= 0 {
            ((self.n + self.d - 1) / self.d) as i64
        } else {
            (self.n / self.d) as i64
        }
    }
    #[inline]
    fn floor(&self) -> i64 {
        if self.n >= 0 {
            (self.n / self.d) as i64
        } else {
            ((self.n - self.d + 1) / self.d) as i64
        }
    }
    /// Shrink to near-lowest terms; called after each rref row step so
    /// the numerator/denominator products stay small (the entries are
    /// Schur complements, whose true sizes are bounded).
    #[inline]
    fn reduce(&mut self) {
        if self.n == 0 {
            self.d = 1;
            return;
        }
        let g = gcd128(self.n.unsigned_abs(), self.d.unsigned_abs());
        if g > 1 {
            self.n /= g as i128;
            self.d /= g as i128;
        }
    }
}

impl std::ops::Neg for Rat {
    type Output = Self;
    fn neg(self) -> Self {
        Rat::new(-self.n, self.d)
    }
}
impl std::ops::Add for Rat {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Rat::new(self.n * o.d + o.n * self.d, self.d * o.d)
    }
}
impl std::ops::Sub for Rat {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Rat::new(self.n * o.d - o.n * self.d, self.d * o.d)
    }
}
impl std::ops::Mul for Rat {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        Rat::new(self.n * o.n, self.d * o.d)
    }
}
impl std::ops::Div for Rat {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        Rat::new(self.n * o.d, self.d * o.n)
    }
}
impl PartialEq for Rat {
    fn eq(&self, o: &Self) -> bool {
        self.n * o.d == o.n * self.d
    }
}
impl Eq for Rat {}
impl PartialOrd for Rat {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Rat {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        (self.n * o.d).cmp(&(o.n * self.d))
    }
}

#[inline]
fn ceil_div(a: i128, b: i128) -> i128 {
    debug_assert!(b > 0);
    if a >= 0 {
        (a + b - 1) / b
    } else {
        a / b
    }
}

#[inline]
fn floor_div(a: i128, b: i128) -> i128 {
    debug_assert!(b > 0);
    if a >= 0 {
        a / b
    } else {
        (a - b + 1) / b
    }
}

#[inline]
fn gcd64(a: i64, b: i64) -> i64 {
    let mut a = a.abs();
    let mut b = b.abs();
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

#[inline]
fn gcd128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

#[inline]
fn lcm(a: i64, b: i64) -> i64 {
    a / gcd64(a, b) * b
}

/// Extended gcd: g = gcd(|a|, |b|), x*a + y*b = g.
fn egcd(a: i64, b: i64) -> (i64, i64, i64) {
    if a == 0 && b == 0 {
        return (0, 0, 0);
    }
    let (mut aa, mut bb) = (a.unsigned_abs(), b.unsigned_abs());
    let (mut x0, mut x1) = (1i64, 0);
    let (mut y0, mut y1) = (0i64, 1);
    while bb != 0 {
        let q = aa / bb;
        let na = aa - q * bb;
        aa = bb;
        bb = na;
        x0 -= (q as i64) * x1;
        std::mem::swap(&mut x0, &mut x1);
        y0 -= (q as i64) * y1;
        std::mem::swap(&mut y0, &mut y1);
    }
    let x = if a < 0 { -x0 } else { x0 };
    let y = if b < 0 { -y0 } else { y0 };
    (aa as i64, x, y)
}

/// `u` with `b.u == 1 (mod m)`; requires gcd(*b, m) == 1.
fn unit_vector(b: &[i64], m: i64) -> ([i64; 3], i64) {
    let mut g = m;
    let mut u = [0i64; 3];
    for (j, &a) in b.iter().enumerate() {
        let (g2, x, y) = egcd(g, a);
        for v in u.iter_mut() {
            *v *= x;
        }
        u[j] += y;
        g = g2;
    }
    debug_assert_eq!(g, 1);
    (u, g)
}

/// Solve `b.s == c (mod D)`, s in Z^r (r <= 3). Returns a particular
/// solution s0 (in [0, m)^r, m = D/g) and a basis of exact integer
/// kernel vectors (kept un-reduced: they span the kernel lattice).
/// None = infeasible.
fn solve1(b: &[i64], c: i64, D: i64) -> Option<([i64; 3], [[i64; 3]; 3], usize)> {
    let r = b.len();
    if r == 0 {
        return if c.rem_euclid(D) == 0 {
            Some(([0i64; 3], [[0i64; 3]; 3], 0))
        } else {
            None
        };
    }
    let mut g = D;
    for &v in b {
        g = gcd64(g, v.abs());
    }
    if c.rem_euclid(g) != 0 {
        return None;
    }
    if g == D {
        let mut K = [[0i64; 3]; 3];
        for i in 0..r {
            K[i][i] = 1;
        }
        return Some(([0i64; 3], K, r));
    }
    let mut b2 = [0i64; 3];
    for (i, &v) in b.iter().enumerate() {
        b2[i] = v / g;
    }
    let m = D / g;
    let c2 = c / g;
    // gcd(*b2, m) == 1 now.
    let j0 = (0..r).find(|&j| b2[j].rem_euclid(m) != 0).unwrap();
    let h = gcd64(b2[j0].abs(), m);
    let bp = b2[j0] / h;
    let mp = m / h;
    let mut rv = [0i64; 3];
    let mut rl = 0usize;
    for j in 0..r {
        if j != j0 {
            rv[rl] = b2[j];
            rl += 1;
        }
    }
    // K1 = kernel of rvec.s == 0 (mod h) in Z^{r-1}.
    let (_, K1, rk1) = solve1(&rv[..rl], 0, h)?;
    let inv = if mp > 1 {
        let (_, x, _) = egcd(bp, mp);
        x.rem_euclid(mp)
    } else {
        0
    };
    // K = span{(s'(k), k) : k in basis(K1)} + {mp * e_{j0}}, where
    // s'(k) = -bp'^{-1} (rvec.k / h) (mod mp). Both generators and K
    // have index m in Z^r and the former is contained in the latter,
    // so K is the kernel.
    let mut K = [[0i64; 3]; 3];
    for (li, k) in K1.iter().enumerate().take(rk1) {
        let mut v = [0i64; 3];
        let mut ki = 0usize;
        for j in 0..r {
            if j != j0 {
                v[j] = k[ki];
                ki += 1;
            }
        }
        let mut s = 0i64;
        for j in 0..rl {
            s += rv[j] * k[j];
        }
        debug_assert_eq!(s.rem_euclid(h), 0);
        v[j0] = if mp > 1 {
            (-(inv * (s / h))).rem_euclid(mp)
        } else {
            0
        };
        K[li] = v;
    }
    let mut ve = [0i64; 3];
    ve[j0] = mp;
    K[rk1] = ve;
    let rank = rk1 + 1;
    debug_assert!(K.iter().take(rank).all(|k| {
        (0..r).map(|j| b2[j] * k[j]).sum::<i64>().rem_euclid(m) == 0
    }));
    let (u, _) = unit_vector(&b2[..r], m);
    let mut s0 = [0i64; 3];
    for j in 0..r {
        s0[j] = (c2 * u[j]).rem_euclid(m);
    }
    Some((s0, K, rank))
}

/// Sequential substitution for the system rows[i].z == rhs[i] (mod D),
/// z in Z^d. Returns (z0, exact integer kernel basis, rank).
fn solve_congr(
    rows: &[[i64; 3]; 13],
    rhs: &[i64; 13],
    nb: usize,
    D: i64,
    d: usize,
) -> Option<([i64; 3], [[i64; 3]; 3], usize)> {
    let mut z0 = [0i64; 3];
    let mut basis = [[0i64; 3]; 3];
    for i in 0..d {
        basis[i][i] = 1;
    }
    let mut rank = d;
    for i in 0..nb {
        // The new congruence restricted to the current lattice
        // z = z0 + s * basis.
        let mut b = [0i64; 3];
        for j in 0..rank {
            let mut acc = 0i64;
            for k in 0..d {
                acc += rows[i][k] * basis[j][k];
            }
            b[j] = acc;
        }
        let mut acc = rhs[i];
        for k in 0..d {
            acc -= rows[i][k] * z0[k];
        }
        let c2 = acc.rem_euclid(D);
        let (s0, K, rank2) = solve1(&b[..rank], c2, D)?;
        let mut nz0 = [0i64; 3];
        for k in 0..d {
            let mut v = z0[k];
            for j in 0..rank {
                v += s0[j] * basis[j][k];
            }
            nz0[k] = v.rem_euclid(D);
        }
        z0 = nz0;
        // The new basis stays exact integer (not mod D): it must span
        // the kernel lattice.
        let mut nbasis = [[0i64; 3]; 3];
        for l in 0..rank2 {
            for k in 0..d {
                let mut v = 0i64;
                for j in 0..rank {
                    v += K[l][j] * basis[j][k];
                }
                nbasis[l][k] = v;
            }
        }
        basis = nbasis;
        rank = rank2;
    }
    Some((z0, basis, rank))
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
    fn tmp_debug_19() {
        std::env::set_var("D10DBG", "1");
        let machines = parse(INPUT).unwrap();
        let m = &machines[19];
        let r = solve_machine(&m.buttons, &m.targets);
        eprintln!("machine 19 -> {:?}", r);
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

    /// Per-machine part-2 costs as computed by the original (slow)
    /// branch-and-bound, one line per machine; used as an independent
    /// ground truth. Skipped when the file is not present.
    #[test]
    fn per_machine_truth_check() {
        let Ok(content) = std::fs::read_to_string("/tmp/d10_rust_pm.txt") else {
            return;
        };
        let mut ref_costs: std::collections::HashMap<usize, u32> = std::collections::HashMap::new();
        for line in content.lines() {
            let mut it = line.split_whitespace();
            let _ = it.next(); // "machine"
            let mi = it.next().and_then(|s| s.trim_end_matches(':').parse().ok());
            let cost = it
                .find_map(|s| s.strip_prefix("cost="))
                .and_then(|s| s.parse().ok());
            if let (Some(mi), Some(c)) = (mi, cost) {
                ref_costs.insert(mi, c);
            }
        }
        let machines = parse(INPUT).unwrap();
        assert_eq!(ref_costs.len(), machines.len());
        for (i, m) in machines.iter().enumerate() {
            let got = solve_machine(&m.buttons, &m.targets).map(|(c, _)| c);
            assert_eq!(got, ref_costs.get(&i).copied(), "machine {i}");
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
