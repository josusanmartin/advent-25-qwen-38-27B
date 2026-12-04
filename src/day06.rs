//! Day 6: Trash Compactor
//!
//! A very wide worksheet: rows of numbers, problems separated by full
//! columns of spaces, and an operator row at the bottom.
//!
//! Part 1: each problem's stacked rows are ordinary numbers; combine
//! them with the operator and sum over all problems.
//!
//! Part 2: problems are written right-to-left, one column at a time —
//! each column's digits (top to bottom, most significant first) form
//! one term, and the operator sits at the bottom of the leftmost
//! column. Combine the terms and sum over all problems.

pub static INPUT: &str = include_str!("../inputs/06.txt");

struct Problem {
    /// Part 1 numbers, top row first.
    rows: Vec<u64>,
    /// Part 2 terms, rightmost column first.
    cols: Vec<u64>,
    op: u8, // b'+' or b'*'
}

fn parse_worksheet(input: &str) -> Result<Vec<Problem>, String> {
    let rows: Vec<&str> = input.lines().collect();
    if rows.len() < 2 {
        return Err("worksheet too small".into());
    }
    let n_rows = rows.len();
    let w = rows[0].len();
    if rows.iter().any(|r| r.len() != w) {
        return Err("ragged worksheet".into());
    }
    let bytes: Vec<Vec<u8>> = rows.iter().map(|r| r.as_bytes().to_vec()).collect();

    // A separator column is space in every row.
    let full_space = |x: usize| -> bool {
        bytes.iter().all(|row| row[x] == b' ')
    };

    let mut problems = Vec::new();
    let mut x = 0;
    while x < w {
        if full_space(x) {
            x += 1;
            continue;
        }
        let x0 = x;
        while x < w && !full_space(x) {
            x += 1;
        }
        let x1 = x; // exclusive
        let mut op = 0u8;
        for xx in x0..x1 {
            match bytes[n_rows - 1][xx] {
                b'+' | b'*' => {
                    if op != 0 {
                        return Err("two operators in one problem".into());
                    }
                    op = bytes[n_rows - 1][xx];
                }
                b' ' => {}
                c => return Err(format!("bad operator character '{}'", c as char)),
            }
        }
        if op == 0 {
            return Err("problem without an operator".into());
        }

        let mut rows_nums = Vec::new();
        for r in 0..n_rows - 1 {
            let s = &bytes[r][x0..x1];
            let a = s.iter().position(|&c| c != b' ').unwrap_or(s.len());
            let b = s.iter().rposition(|&c| c != b' ').map(|i| i + 1).unwrap_or(0);
            if a < b {
                let digits = &s[a..b];
                if !digits.iter().all(|&c| c.is_ascii_digit()) {
                    return Err("non-digit character in a number".into());
                }
                let v: u64 = digits.iter().map(|&c| (c - b'0') as u64).fold(0, |acc, d| acc * 10 + d);
                rows_nums.push(v);
            }
        }

        let mut cols = Vec::new();
        for xx in (x0..x1).rev() {
            let mut v: u64 = 0;
            let mut any = false;
            for r in 0..n_rows - 1 {
                let c = bytes[r][xx];
                if c == b' ' {
                    continue;
                }
                if !c.is_ascii_digit() {
                    return Err(format!("bad character '{}' in column", c as char));
                }
                v = v * 10 + (c - b'0') as u64;
                any = true;
            }
            if any {
                cols.push(v);
            }
        }
        if rows_nums.is_empty() || cols.is_empty() {
            return Err("problem without numbers".into());
        }
        problems.push(Problem { rows: rows_nums, cols, op });
    }
    if problems.is_empty() {
        return Err("no problems in worksheet".into());
    }
    Ok(problems)
}

#[inline]
fn fold_op(terms: &[u64], op: u8) -> u64 {
    if op == b'+' {
        terms.iter().sum()
    } else {
        terms.iter().product()
    }
}

pub fn part1(input: &str) -> Result<u64, String> {
    let problems = parse_worksheet(input)?;
    Ok(problems.iter().map(|p| fold_op(&p.rows, p.op)).sum())
}

pub fn part2(input: &str) -> Result<u64, String> {
    let problems = parse_worksheet(input)?;
    Ok(problems.iter().map(|p| fold_op(&p.cols, p.op)).sum())
}

pub fn both(input: &str) -> Result<(u64, u64), String> {
    Ok((part1(input)?, part2(input)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "123 328  51 64 \n 45 64  387 23 \n  6 98  215 314\n*   +   *   +  \n";

    #[test]
    fn example_answers() {
        assert_eq!(part1(EXAMPLE), Ok(4_277_556));
        assert_eq!(part2(EXAMPLE), Ok(3_263_827));
    }

    #[test]
    fn both_vs_parts_real_input() {
        let (a, b) = both(INPUT).unwrap();
        assert_eq!(a, part1(INPUT).unwrap());
        assert_eq!(b, part2(INPUT).unwrap());
    }

    #[test]
    fn single_cell_problems() {
        let s = "7 9\n+ *\n";
        assert_eq!(part1(s), Ok(16));
        assert_eq!(part2(s), Ok(16));
    }

    #[test]
    fn rejects_bad_input() {
        assert!(part1("123\n").is_err()); // no operator row
        assert!(part1("12 34\nx  +\n").is_err());
    }
}
