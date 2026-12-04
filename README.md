# AdventOfCode2026

Solutions to AoC2026 in Rust.

# Use

```sh
./run [N]
```
where `N` is the day you want to evaluate. Leaving it out runs all days.

## Development

Copy and paste `day00` template module and increment suitably and add `mod dayXY;` in `main.rs`.

Build script in `build.rs` scans for `dayXY/mod.rs` files and generates `days_generated.rs` with a `get(day: u32)` implementation that has an arm for each day.

## AI usage

No AI assistance was used during development of this code, except for a small part in the `build.rs` script.
