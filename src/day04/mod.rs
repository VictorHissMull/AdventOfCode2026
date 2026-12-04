use std::sync::BarrierWaitResult;

use crate::solution;

static INPUT: &'static str = include_str!("input.txt");

pub struct Day {}

impl solution::Solution for Day {
    fn get_solution(&self, partone: bool) -> Result<Option<Box<str>>, Box<dyn std::error::Error>> {
        if partone {
            Ok(Some(solve(INPUT).to_string().into_boxed_str()))
        } else {
            // Ok(Some(solve_part2(INPUT)))

            Ok(None)
        }
    }
}

const INSTRUCTIONS: &'static str = "roygbv";

fn solve(input: &str) -> u64 {
    input.lines().map(count_smallest_instruction).sum()
}

fn count_smallest_instruction(barcode: &str) -> u64 {
    let mut instructions = String::with_capacity(barcode.len());
    let mut code_it = barcode.chars();

    while !can_print_barcode(&instructions, barcode) {
        if let Some(next) = code_it.next() {
            instructions.push(next);
            if next == '?' {
                for next in INSTRUCTIONS.chars() {
                    _ = instructions.pop();
                    instructions.push(next);
                    if can_print_barcode(&instructions, barcode) {
                        break;
                    }
                }
            }
        }
    }
    instructions.len() as u64
}

fn can_print_barcode(instructions: &str, barcode: &str) -> bool {
    println!("Testing {instructions}");
    if instructions.len() == 0 {
        return false;
    }
    let pattern = std::iter::repeat(instructions).flat_map(str::chars);
    barcode
        .chars()
        .zip(pattern)
        .all(|(l, r)| r == '?' || l == r)
}

// fn solve_part2(input: &str) -> Result<Box<str>, Box<dyn std::error::Error>> {
//     Ok(INPUT.into())
// }

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLE: &'static str = include_str!("example.txt");

    #[test]
    fn test_solve() {
        assert_eq!(16, solve(EXAMPLE));
    }
}
