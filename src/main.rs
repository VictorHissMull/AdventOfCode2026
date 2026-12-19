use advent_of_code_2026::days;
use clap::Parser;
use std::time::Instant;

/// Run an Advent of Code solution.
///
/// No arguments: Run all days
#[derive(Parser)]
struct Cli {
    /// Day to run, e.g. `0` (template), `1` or `12`
    #[arg(value_name = "DAY", conflicts_with = "day_flag")]
    day_positional: Option<u8>,

    /// Day to run, e.g. `--day 12`
    #[arg(long = "day", value_name = "DAY")]
    day_flag: Option<u8>,

    /// Part to run, e.g. `--part 2`. Ignored if no day specified.
    #[arg(long = "part", value_name = "PART")]
    part: Option<u8>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let day = cli.day_positional.or(cli.day_flag);
    let part = cli.part;

    if let Some(day) = day {
        run(day, part)?;
    } else {
        for &day in days::DAYS.iter().skip(1) {
            println!("Day {day:02}");
            run(day, None)?;
            println!();
        }
    }
    Ok(())
}

fn run(day: u8, part: Option<u8>) -> Result<(), Box<dyn std::error::Error>> {
    let day = days::get(day).ok_or(format!("no solution for day {day}"))?;

    let mut start = Instant::now();
    let partone = day.get_solution(true)?;
    let mut elapsed = start.elapsed();

    let (run_part1, run_part2) = match part {
        None => (true, true),
        Some(part) if part == 1 => (true, false),
        Some(part) if part == 2 => (false, true),
        _ => panic!("Unknown part argument: {part:?}"),
    };

    if run_part1 {
        println!("Part 1: {}", partone.unwrap());
        println!("  (in {:?})", elapsed);
    }
    if run_part2 {
        start = Instant::now();
        if let Some(parttwo) = day.get_solution(false)? {
            elapsed = start.elapsed();
            println!("Part 2: {parttwo}");
            println!("  (in {:?})", elapsed);
        }
    }

    Ok(())
}
