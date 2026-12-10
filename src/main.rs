mod day00;
mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;
mod day07;
mod day08;
mod day09;
mod day10;

mod days;
mod solution;
mod tracing;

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
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let day = cli.day_positional.or(cli.day_flag);

    if let Some(day) = day {
        run(day)?;
    } else {
        for &day in days::DAYS.iter().skip(1) {
            println!("Day {day:02}");
            run(day)?;
            println!();
        }
    }
    Ok(())
}

fn run(day: u8) -> Result<(), Box<dyn std::error::Error>> {
    let day = days::get(day).ok_or(format!("no solution for day {day}"))?;

    let mut start = Instant::now();
    let partone = day.get_solution(true)?;
    let mut elapsed = start.elapsed();

    println!("Part 1: {}", partone.unwrap());
    println!("  (in {:?})", elapsed);

    start = Instant::now();
    if let Some(parttwo) = day.get_solution(false)? {
        elapsed = start.elapsed();
        println!("Part 2: {parttwo}");
        println!("  (in {:?})", elapsed);
    }

    Ok(())
}
