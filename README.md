# AdventOfCode2026

My solutions to AoC2026 in Rust.

# Use

```sh
./run [day]
```
where `day` is the day you want to evaluate. Leaving it out runs all days.
Example: `./run 6` will run day 06.

```sh
./bench [day] [part]
```

to run the benchmark for `day` and `part` you are interested in.
Leaving out `part` benchmarks both parts and leaving out `day` benchmarks all days.

## Development

Copy and paste `day00` template module and increment suitably and add `mod dayXY;` in `main.rs`.

Build script in `build.rs` scans for `dayXY/mod.rs` files and generates `days_generated.rs` with a `get(day: u32)` implementation that has an arm for each day.

Formatting:

- `.rs` files with rustfmt via `cargo fmt`
- `.toml` files with:
  - `taplo-cli` via `taplo fmt`
  - `Cargo.toml` additionallly with `cargo-sort` via `cargo sort`

## AI usage

No AI assistance was used during development of this code, except for a small part in the `build.rs` script.
