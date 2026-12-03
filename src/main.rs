mod day00;
mod day01;
mod day02;
mod day03;
mod days;
mod solution;

use clap::Parser;

/// Run an Advent of Code solution.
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
    let day = cli
        .day_positional
        .or(cli.day_flag)
        .ok_or("no day given: pass DAY or --day DAY")?;

    let day = days::get(day).ok_or(format!("no solution for day {day}"))?;
    let partone = day.get_solution(true)?;
    println!("Part 1: {}", partone.unwrap());
    if let Some(parttwo) = day.get_solution(false)? {
        println!("Part 2: {parttwo}");
    }

    Ok(())
}
