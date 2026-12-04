//! Day 11: Reactor
//!
//! A directed graph of devices; data only ever flows forward, so the
//! graph is a DAG. Part 1: the number of paths from `you` to `out`.
//! Part 2: the number of paths from `svr` to `out` that visit both
//! `dac` and `fft` (in any order) — a path-counting DP over
//! `(node, visited_dac, visited_fft)` states in topological order.

pub static INPUT: &str = include_str!("../inputs/11.txt");

use std::collections::HashMap;

fn parse(input: &str) -> Result<(Vec<String>, Vec<Vec<usize>>), String> {
    let mut names: Vec<String> = Vec::new();
    let mut idx: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let mut adj: Vec<Vec<usize>> = Vec::new();
    let intern = |name: &str, names: &mut Vec<String>, idx: &mut HashMap<String, usize>, adj: &mut Vec<Vec<usize>>| {
        if let Some(&i) = idx.get(name) {
            i
        } else {
            let i = names.len();
            names.push(name.to_string());
            idx.insert(name.to_string(), i);
            adj.push(Vec::new());
            i
        }
    };

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Some((name, rest)) = line.split_once(':') else {
            return Err(format!("bad line '{}'", line));
        };
        let name = name.trim();
        if name.is_empty() {
            return Err(format!("empty device name in '{}'", line));
        }
        let i = intern(name, &mut names, &mut idx, &mut adj);
        let mut saw_target = false;
        for d in rest.split_whitespace() {
            let j = intern(d, &mut names, &mut idx, &mut adj);
            adj[i].push(j);
            saw_target = true;
        }
        if !saw_target && rest.trim().is_empty() {
            return Err(format!("no outputs listed for '{}'", name));
        }
    }
    if names.is_empty() {
        return Err("no devices in input".into());
    }
    Ok((names, adj))
}

/// Topological order (Kahn). Errors if the graph has a cycle.
fn topo_order(adj: &[Vec<usize>], n: usize) -> Result<Vec<usize>, String> {
    let mut indeg = vec![0usize; n];
    for a in adj {
        for &v in a {
            indeg[v] += 1;
        }
    }
    let mut queue: Vec<usize> = (0..n).filter(|&i| indeg[i] == 0).collect();
    let mut topo: Vec<usize> = Vec::with_capacity(n);
    let mut head = 0;
    while head < queue.len() {
        let u = queue[head];
        head += 1;
        topo.push(u);
        for &v in &adj[u] {
            indeg[v] -= 1;
            if indeg[v] == 0 {
                queue.push(v);
            }
        }
    }
    if topo.len() != n {
        return Err("device graph has a cycle".into());
    }
    Ok(topo)
}

/// Number of paths from `start` to `goal`.
fn count_paths(adj: &[Vec<usize>], n: usize, start: usize, goal: usize) -> Result<u128, String> {
    let order = topo_order(adj, n)?;
    let mut dp = vec![0u128; n];
    dp[start] = 1;
    for &u in &order {
        let v = dp[u];
        if v == 0 {
            continue;
        }
        for &w in &adj[u] {
            dp[w] += v;
        }
    }
    Ok(dp[goal])
}

/// Number of paths from `start` to `goal` that visit both `dac` and
/// `fft` (in any order). DP over `node x 4 flag states`, where the
/// flags are (visited_dac, visited_fft).
fn count_paths_both(
    adj: &[Vec<usize>],
    n: usize,
    start: usize,
    goal: usize,
    dac: usize,
    fft: usize,
) -> Result<u128, String> {
    let order = topo_order(adj, n)?;
    let flag_of = |node: usize| -> usize {
        let d = if node == dac {
            1
        } else {
            0
        };
        let f = if node == fft {
            2
        } else {
            0
        };
        d | f
    };
    let mut dp = vec![0u128; n * 4];
    dp[start * 4 + flag_of(start)] = 1;
    for &u in &order {
        for f in 0..4 {
            let v = dp[u * 4 + f];
            if v == 0 {
                continue;
            }
            for &w in &adj[u] {
                dp[w * 4 + (f | flag_of(w))] += v;
            }
        }
    }
    Ok(dp[goal * 4 + 3])
}

pub fn part1(input: &str) -> Result<u64, String> {
    let (names, adj) = parse(input)?;
    let n = names.len();
    let you = names.iter().position(|s| s == "you").ok_or("no 'you' device")?;
    let out = names.iter().position(|s| s == "out").ok_or("no 'out' device")?;
    Ok(count_paths(&adj, n, you, out)? as u64)
}

pub fn part2(input: &str) -> Result<u64, String> {
    let (names, adj) = parse(input)?;
    let n = names.len();
    let svr = names.iter().position(|s| s == "svr").ok_or("no 'svr' device")?;
    let out = names.iter().position(|s| s == "out").ok_or("no 'out' device")?;
    let dac = names.iter().position(|s| s == "dac").ok_or("no 'dac' device")?;
    let fft = names.iter().position(|s| s == "fft").ok_or("no 'fft' device")?;
    Ok(count_paths_both(&adj, n, svr, out, dac, fft)? as u64)
}

pub fn both(input: &str) -> Result<(u64, u64), String> {
    let (names, adj) = parse(input)?;
    let n = names.len();
    let you = names.iter().position(|s| s == "you").ok_or("no 'you' device")?;
    let svr = names.iter().position(|s| s == "svr").ok_or("no 'svr' device")?;
    let out = names.iter().position(|s| s == "out").ok_or("no 'out' device")?;
    let dac = names.iter().position(|s| s == "dac").ok_or("no 'dac' device")?;
    let fft = names.iter().position(|s| s == "fft").ok_or("no 'fft' device")?;
    let t1 = count_paths(&adj, n, you, out)? as u64;
    let t2 = count_paths_both(&adj, n, svr, out, dac, fft)? as u64;
    Ok((t1, t2))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1: &str = "aaa: you hhh\nyou: bbb ccc\nbbb: ddd eee\nccc: ddd eee fff\n\
                           ddd: ggg\neee: out\nfff: out\nggg: out\nhhh: ccc fff iii\niii: out\n";

    const EXAMPLE2: &str = "svr: aaa bbb\naaa: fft\nfft: ccc\nbbb: tty\ntty: ccc\n\
                           ccc: ddd eee\nddd: hub\nhub: fff\neee: dac\ndac: fff\n\
                           fff: ggg hhh\nggg: out\nhhh: out\n";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE1), Ok(5));
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE2), Ok(2));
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
        assert!(parse("aaa\n").is_err());
        // Cycles parse fine but make path counting fail.
        assert!(part1("you: aaa\naaa: you\nout: out\n").is_err());
    }
}
