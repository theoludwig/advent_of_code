<h1 align="center">theoludwig/advent_of_code</h1>

<p align="center">
  <strong>My Solutions for the <a href="https://adventofcode.com/">Advent of Code</a>, implemented in the <a href="https://www.rust-lang.org/">Rust Programming Language</a>.</strong>
</p>

## Days Progress

### [2026](./advent_2026)

- [Day 1 (`**`)](./advent_2026/puzzle_2026_day_1)
- [Day 2 (`*`)](./advent_2026/puzzle_2026_day_2)

### [2024](./advent_2024)

- [Day 1 (`**`)](./advent_2024/puzzle_2024_day_1)
- [Day 2 (`**`)](./advent_2024/puzzle_2024_day_2)

### [2023](./advent_2023)

- [Day 1 (`**`)](./advent_2023/puzzle_2023_day_1)
- [Day 2 (`**`)](./advent_2023/puzzle_2023_day_2)
- [Day 3 (`**`)](./advent_2023/puzzle_2023_day_3)
- [Day 4 (`**`)](./advent_2023/puzzle_2023_day_4)
- [Day 5 (`**`)](./advent_2023/puzzle_2023_day_5)
- [Day 6 (`**`)](./advent_2023/puzzle_2023_day_6)
- [Day 7 (`*`)](./advent_2023/puzzle_2023_day_7)
- [Day 8 (`*`)](./advent_2023/puzzle_2023_day_8)

## Prerequisite: Rust Toolchain

The [Rust](https://www.rust-lang.org/) version is pinned in [`rust-toolchain.toml`](./rust-toolchain.toml). Install it with [rustup](https://rustup.rs/) by running `rustup install` inside the repository.

## Usage

```sh
# Run a specific day's challenge (e.g. Day 1 of 2023)
cargo run --package puzzle_2023_day_1
cargo test --package puzzle_2023_day_1

# Create a new day's challenge (e.g. Day 1 of 2023)
cd advent_2023
cargo new puzzle_2023_day_1

# Build, Lint, and Test Usage
cargo build
cargo test
cargo clippy --all-targets
cargo fmt --check
```
