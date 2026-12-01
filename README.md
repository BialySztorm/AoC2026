# Advent of Code 2026

Personal Rust solutions for [Advent of Code 2026](https://adventofcode.com/2026).

## Purpose

This repo exists to practice Rust. **Puzzle solutions are written by hand, not by AI** —
that's the whole point of doing AoC. Anything beyond the project scaffolding below
(input/output plumbing, build setup) is not something an assistant should write here.

## Layout

```
src/
  main.rs      CLI entry point: `cargo run -- <day>`
  input.rs     reads inputs/dayXX.txt
  output.rs    writes outputs/dayXX_partN.txt (local log of submitted answers)
inputs/        puzzle inputs, one per day (gitignored — personal AoC data, not committed)
outputs/       recorded answers per day/part (gitignored)
```

Day solutions aren't scaffolded in advance — add `src/days/dayXX.rs` yourself as you go,
and wire it into `main.rs` where the comment points.

## Running

```sh
cargo run -- 1      # loads inputs/day01.txt
```

## Fetching puzzle input

Inputs are downloaded with [`aoc-cli`](https://github.com/scarvalhojr/aoc-cli):

```sh
cargo install aoc-cli
```

Store your AoC session cookie once (see `aoc --help` / the tool's README for the exact
flag — it's typically read from `~/.adventofcode.session` or a `--session-file` option),
then download a day's input into this project's layout, e.g.:

```sh
aoc download --day 1 --year 2026 --input-only --overwrite --input-file inputs/day01.txt
```

Check `aoc --help` for the current flag names if this differs from your installed version.
