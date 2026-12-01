# AdventOfCode2026

Solutions to AoC2026 in Rust.

# Use

```sh
cargo run N
```
where `N` is the day you want to evaluate.

## Development

Copy and paste `day00` template module and increment suitably. Build script in `build.rs` scans for `dayXY/mod.rs` files and generates `days_generated.rs` with a `get(day: u32)` implementation that has an arm for each day.

