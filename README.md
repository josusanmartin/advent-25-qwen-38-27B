# Advent of Code 2025 in Rust

All twelve days, both parts each, solved and verified on the
[Advent of Code 2025](https://adventofcode.com/2025) calendar (24/24 stars).
Answers:

| Day | Part 1 | Part 2 |
| ---: | ---: | ---: |
| 1 | 964 | 5872 |
| 2 | 20223751480 | 30260171216 |
| 3 | 17085 | 169408143086082 |
| 4 | 1344 | 8112 |
| 5 | 567 | 354149806372909 |
| 6 | 6503327062445 | 9640641878593 |
| 7 | 1581 | 73007003089792 |
| 8 | 102816 | 100011612 |
| 9 | 4750092396 | 1468516555 |
| 10 | 459 | 18687 |
| 11 | 423 | 333657640517376 |
| 12 | 510 | 0 |

Day 12 part 2 is a meta part: the puzzle text asks for nothing computable,
and `0` is the answer the site accepts.

On an AMD Ryzen 5 2600 (6 cores / 12 threads, 3.4 GHz), solving all twelve
days both parts took a median of **373 ms** wall-clock in parallel and
**492 ms** sequential, measured as the median of five 100-iteration
in-process benchmark runs. The two heavy days (10 and 12) account for 85% of
the total — see the per-day table below.

I started this project to learn Rust and to benchmark against my own
[M3 Max 2025 solutions](#comparison-with-the-m3-max-reference). The runner
covers all twelve days.

## Quick start

With Rust and Cargo installed, clone the repository and run all twelve days
with the bundled inputs. [Install Rust](https://rustup.rs/)

```sh
git clone https://github.com/josusanmartin/advent-25.git
cd advent-25
cargo run --release -- all
```

The runner prints answers to stdout and timings to stderr. An all-days run
also writes the answers in day order to `output/answers.txt`.

```sh
cargo run --release -- 3                  # Both parts of Day 3
cargo run --release -- 2 1                 # Day 2, part 1 only
cargo run --release -- all seq             # Run the days one at a time
ADVENT_HIDE_TIMING=1 cargo run --release -- all   # Hide solver timings
cargo test --release
```

To use your own input, replace `inputs/NN.txt` and rerun the Cargo command.
The solver uses the input embedded at compile time. [Input files](inputs/)

For profiling, `PPROF=1 PPROF_LOOPS=200 cargo run --release -- 10` writes a
flamegraph to `day10_flame.svg` and a symbol table to `day10_top.txt`.

## Where the speed came from

**Day 1 (Secret Entrance).** One pass over the rotations with mod-100
arithmetic. Part 2 counts clicks through 0 with a closed form per rotation
— the first hit distance `first`, then `(dist - first) / 100 + 1` hits — so
there is no per-click loop.

**Day 2 (Gift Shop).** Invalid IDs are repetitions of a digit block, so
instead of scanning the huge ID ranges, candidates are *generated*: an
invalid ID of length `L` is `w * (1 + 10^m + 10^(2m) + …)` for a
factorization `L = k·m` (k ≥ 2); each range bounds `w`, and a `HashSet`
deduplicates IDs that admit several factorizations (111111 = 111² = 11³).

**Day 3 (Lobby).** Largest fixed-length subsequence: the classic greedy —
at each position take the largest digit that still leaves enough remaining
digits to fill the rest. One pass per part.

**Day 4 (Printing Department).** Part 2 removes all initially accessible
rolls, repeatedly — the complement of the (3-neighbor) 4-core, which is
unique, so a single queue-based peeling pass is exact.

**Day 5 (Cafeteria).** Both parts reduce to sorting the ranges and merging
them into a disjoint union; part 1 is a membership test, part 2 the union
size.

**Day 6 (Trash Compactor).** The worksheet is very wide, so it is parsed as
column runs rather than rows. Part 2 reads each column top-to-bottom (most
significant first) into one term; the operator sits at the bottom of the
leftmost column.

**Day 7 (Laboratories).** Beam states `(cell, moving down)` form a DAG
because rows strictly increase along any beam. Part 1 counts the reachable
splitter states; part 2 counts distinct journeys with a path-count DP in
topological order (beams merge classically for part 1, so each state is
counted once there).

**Day 8 (Playground).** Pairs are drawn from a min-heap — O(n²) generate +
bottom-up heapify, amortized O(1) per pop — instead of a full sort: Kruskal
only consumes the ordered prefix it needs, and the real input completes
after 4,644 of 499,500 pairs (~0.9%).

**Day 9 (Movie Theater).** The loop interior is tested without rasterizing
the huge grid: a half-open scanline rule splits columns into slabs (247 for
the real input) with precomputed forbidden row intervals. Candidate
rectangles are sorted by decreasing area with 16-byte `(area, index)` keys;
the first rectangle whose spanned slabs have no forbidden overlap wins.

**Day 10 (Factory).** Part 1 is a minimum-weight GF(2) problem: Gray-code
enumeration of all 2^13 button subsets costs one XOR per parity vector.
Part 2 is an integer program (min presses so every counter reaches its
target exactly), solved exactly by branch-and-bound over
`(active buttons, deficit vector)` states: state reduction (zero-counter
bans, singleton forcing) with accumulated cost, a Farkas subset bound, and
an f64 LP relaxation bound computed by rank-correct basic-solution
enumeration (enabled once a search shows it needs it). Memoization keys on
the reduced state and tracks the cost under which each state was explored.
All 171 machines solve in ~120 ms; every machine's answer was cross-checked
against an independent exact MIP solver (HiGHS).

**Day 11 (Reactor).** Data only flows forward, so the device graph is a
DAG. Part 1 is path counting in topological order; part 2 counts paths from
`svr` to `out` that visit both `dac` and `fft` with a DP over
`(node, visited_dac, visited_fft)` states.

**Day 12 (Christmas Tree Farm).** The placement geometry depends only on
the region size, so the 1,000 regions share 250 static placement tables
(one per distinct size). Each region is a backtracking search over a bitboard
grid with per-shape legality bitsets, most-constrained-shape branching, and
a `legal ≥ remaining copies` prune; the search is small in practice (≤256
nodes for any real region) — the per-size table builds dominate, and they
run concurrently on the Rayon pool (six threads, one per physical core).
Build with `--no-default-features` for a single-threaded solver.

**Parallelism.** The benchmark's parallel mode runs the twelve days
concurrently on the Rayon pool; day 12 additionally parallelizes its own
size groups. Override the pool size with `RAYON_NUM_THREADS`.

## Comparison with the M3 Max reference

My 2025 solutions were also benchmarked on an M3 Max with the same
methodology in spirit (100 iterations per process, medians; there: 7
processes × 100 iterations, median of medians). Side by side, medians of
100-iteration runs:

| Day | Puzzle | Ryzen 5 2600 | M3 Max | Ratio |
| ---: | --- | ---: | ---: | ---: |
| 1 | Secret Entrance | 227 µs | 18 µs | 12.6× |
| 2 | Gift Shop | 68 µs | 9 µs | 7.6× |
| 3 | Lobby | 274 µs | 124 µs | 2.2× |
| 4 | Printing Department | 787 µs | 278 µs | 2.8× |
| 5 | Cafeteria | 132 µs | 31 µs | 4.3× |
| 6 | Trash Compactor | 483 µs | 90 µs | 5.4× |
| 7 | Laboratories | 191 µs | 38 µs | 5.0× |
| 8 | Playground | 6.64 ms | 727 µs | 9.1× |
| 9 | Movie Theater | 15.88 ms | 527 µs | 30× |
| 10 | Factory | 120.39 ms | 292 µs | 412× |
| 11 | Reactor | 318 µs | 63 µs | 5.0× |
| 12 | Christmas Tree Farm | 345.93 ms | 119 µs | 2 907× |
| | **12 days, parallel wall** | **373.29 ms** | **0.805 ms** | 464× |
| | **12 days, sequential** | **492.03 ms** | **2.34 ms** | 210× |

Reading the ratios honestly:

- **Days 1–8 and 11 (2–13×) mix hardware with implementation.** The
  Ryzen 5 2600 is a 2019 6-core Zen+ part (3.4 GHz, ~47 GB/s DDR4); the
  M3 Max has roughly 2–3× the single-core speed and ~8× the memory
  bandwidth. The same-hardware table below separates the two effects.
- **Days 9, 10 and 12 exceed the hardware gap — those are algorithmic
  differences** (8.3×, 167× and 1 912× on identical hardware, per the
  same-hardware table below). I did not consult the M3 Max 2025 solution
  code when writing these solvers, so the gaps are identified, not
  diagnosed. Day 12: my per-size placement-table builds cost ~1.35 s
  total across the 250 distinct sizes (~0.22 s wall on six threads); the
  M3 Max number of 119 µs for 1,000 regions implies almost no per-region
  work at all. Day 10: my exact branch-and-bound ILP solver averages
  ~0.7 ms per machine; 292 µs for 171 machines is ~1.7 µs each, which no
  general integer search achieves, so the faster method must exploit
  structure I'm missing.
- **Measurement caveats.** The Ryzen numbers were measured on a shared
  machine whose background load (including the AI session that wrote this
  code) kept ~1 of 6 cores busy; a true quiet window was not available.
  Medians of 100 iterations are fairly robust to that, but sub-millisecond
  cells carry ±20–30% noise. The M3 Max numbers were measured under the
  author's usual quiet conditions.

## Same-hardware comparison (both codebases on the Ryzen)

The table above mixes two effects: the hardware delta and the difference
between the two codebases. To isolate the latter, the M3 Max solution
code was run unmodified on this machine (release build from the public
repository, inputs identical apart from a trailing newline on day 10)
and interleaved with this repository's binary: 7 pairs of runs, each a
100-iteration benchmark process, alternating ref/mine so load drift
cancels. Both sides are very stable across the 7 runs (per-day medians
vary by less than 5%).

| Day | Puzzle | This repo (Ryzen) | M3 solutions (Ryzen) | Ratio |
| ---: | --- | ---: | ---: | ---: |
| 1 | Secret Entrance | 228 µs | 59 µs | 3.9× |
| 2 | Gift Shop | 69 µs | 27 µs | 2.6× |
| 3 | Lobby | 278 µs | 201 µs | 1.4× |
| 4 | Printing Department | 791 µs | 515 µs | 1.5× |
| 5 | Cafeteria | 134 µs | 62 µs | 2.2× |
| 6 | Trash Compactor | 475 µs | 147 µs | 3.2× |
| 7 | Laboratories | 196 µs | 62 µs | 3.2× |
| 8 | Playground | 6.68 ms | 3.18 ms | 2.1× |
| 9 | Movie Theater | 16.05 ms | 1.93 ms | 8.3× |
| 10 | Factory | 120.29 ms | 720 µs | 167× |
| 11 | Reactor | 323 µs | 156 µs | 2.1× |
| 12 | Christmas Tree Farm | 409.25 ms | 214 µs | 1 912× |
| | **12 days, parallel wall** | **422.18 ms** | **3.70 ms** | 114× |
| | **12 days, sequential** | **554.62 ms** | **7.33 ms** | 76× |

Each cell is the median of the seven per-run medians. Identical
hardware, so the ratios are pure codebase difference:

- Days 1–7 and 11 differ by 1.4–3.9× — implementation-level
  differences (parsing, data structures).
- Day 8 differs by 2.1×.
- Days 9, 10 and 12 differ by 8.3×, 167× and 1 912× — different
  algorithms for the hard parts.

Sanity check on the hardware delta: the M3 solutions' own numbers move
only 1.6–4.4× between the M3 Max and this Ryzen (day 12: 119 µs →
214 µs; day 10: 292 µs → 720 µs). The M3 comparison above therefore
decomposes into hardware × algorithm: day 12 1.8× × 1 912×, day 10
2.5× × 167×, day 9 3.7× × 8.3×.

## Reproduce the measurements

For solver time, run the in-process benchmark. It uses the embedded inputs,
measures each day during the sequential pass, and reports elapsed time for
the whole set in both modes over 100 iterations. To repeat the headline
measurement, run this command five times and take the median of the five
values in the **Parallel** row, **Median** column under **WALL-CLOCK
TIMES**. [Benchmark source](src/bin/benchmark.rs)

```sh
cargo run --release --bin benchmark
```

For end-to-end time, build the CLI and time the executable in fresh
processes (e.g. with [Hyperfine](https://github.com/sharkdp/hyperfine);
each sample includes process startup, Rayon pool initialization, printing,
and writing `output/answers.txt`):

```sh
cargo build --release --bin advent-25
hyperfine --warmup 10 --runs 100 -N './target/release/advent-25 all'
```

On this machine a one-shot `advent-25 all` ran at **501.40 ms** median
(478.27 ms min) over 51 fresh processes. Local timings vary with hardware
and system load.

### Detailed solver timings

Each cell is the median of the corresponding statistic across five
100-iteration benchmark processes (Ryzen 5 2600, shared box, see the
caveats above).

| Day | Mean | Median | Min | Max |
| --- | ---: | ---: | ---: | ---: |
| 1 | 234 µs | 227 µs | 222 µs | 673 µs |
| 2 | 71.0 µs | 68.0 µs | 65.0 µs | 164 µs |
| 3 | 279 µs | 274 µs | 252 µs | 505 µs |
| 4 | 801 µs | 787 µs | 756 µs | 1.41 ms |
| 5 | 135 µs | 132 µs | 130 µs | 228 µs |
| 6 | 493 µs | 483 µs | 437 µs | 1.21 ms |
| 7 | 203 µs | 191 µs | 174 µs | 1.28 ms |
| 8 | 6.75 ms | 6.64 ms | 6.56 ms | 16.25 ms |
| 9 | 15.97 ms | 15.88 ms | 15.53 ms | 19.24 ms |
| 10 | 120.63 ms | 120.39 ms | 118.88 ms | 123.54 ms |
| 11 | 320 µs | 318 µs | 290 µs | 360 µs |
| 12 | 346.79 ms | 345.93 ms | 336.96 ms | 377.17 ms |
| **Tot** | **492.93 ms** | **491.61 ms** | **480.04 ms** | **542.61 ms** |

Wall-clock time across all twelve days

| Mode | Mean | Median | Min | Max |
| --- | ---: | ---: | ---: | ---: |
| **Parallel** | 371.86 ms | 373.29 ms | 349.22 ms | 405.76 ms |
| **Sequential** | 492.96 ms | 492.03 ms | 482.28 ms | 522.18 ms |
