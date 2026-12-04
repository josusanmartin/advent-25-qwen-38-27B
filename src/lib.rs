pub mod day01;
pub mod day02;
pub mod day03;
pub mod day04;
pub mod day05;
pub mod day06;
pub mod day07;
pub mod day08;
pub mod day09;
pub mod day10;
pub mod day11;
pub mod day12;

pub const IMPLEMENTED_DAYS: [u8; 12] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];

/// Thread count for the global rayon pool, and the code that builds it
/// exactly once. The target machine has 6 physical cores; one worker per
/// core is the warm-loop optimum (SMT siblings cost more than they save).
/// `RAYON_NUM_THREADS` overrides.
#[cfg(feature = "parallel")]
pub fn init_rayon_pool() {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(|| {
        let threads = std::env::var("RAYON_NUM_THREADS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(6);
        // A pool may already exist (rayon creates one lazily); in that
        // case keep it rather than panicking.
        let _ = rayon::ThreadPoolBuilder::new().num_threads(threads).build_global();
    });
}

#[derive(Copy, Clone, Debug)]
pub enum Part {
    One,
    Two,
    Both,
}

impl Part {
    pub fn from_str(raw: &str) -> Result<Self, String> {
        match raw {
            "1" | "one" | "One" => Ok(Self::One),
            "2" | "two" | "Two" => Ok(Self::Two),
            "both" | "Both" | "all" | "*" | "0" => Ok(Self::Both),
            other => Err(format!("part must be 1, 2, or both, got '{}'", other)),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Part::One => "1",
            Part::Two => "2",
            Part::Both => "both",
        }
    }
}

/// Solve one day/part. Returns "Part 1: ..\nPart 2: .." for `Both`.
/// Day 12's part 2 is the meta part of the puzzle and is always 0.
pub fn solve(day: u8, part: Part, input: &str) -> Result<String, String> {
    if !(1..=12).contains(&day) {
        return Err(format!("day must be between 1 and 12, got {}", day));
    }

    macro_rules! numeric_day {
        ($day:ident) => {{
            match part {
                Part::One => $day::part1(input).map(|n| n.to_string()),
                Part::Two => $day::part2(input).map(|n| n.to_string()),
                Part::Both => {
                    let (p1, p2) = $day::both(input)?;
                    Ok(format!("Part 1: {}\nPart 2: {}", p1, p2))
                }
            }
        }};
    }

    match day {
        1 => numeric_day!(day01),
        2 => numeric_day!(day02),
        3 => numeric_day!(day03),
        4 => numeric_day!(day04),
        5 => numeric_day!(day05),
        6 => numeric_day!(day06),
        7 => numeric_day!(day07),
        8 => numeric_day!(day08),
        9 => numeric_day!(day09),
        10 => numeric_day!(day10),
        11 => numeric_day!(day11),
        12 => numeric_day!(day12),
        _ => unreachable!("day range checked above"),
    }
}
