use itertools::iproduct;
use std::{collections::HashSet, iter, str::FromStr};

use crate::solution;

static INPUT: &str = include_str!("input.txt");

pub struct Day {}

impl solution::Solution for Day {
    fn get_solution(&self, partone: bool) -> Result<Option<Box<str>>, Box<dyn std::error::Error>> {
        if partone {
            Ok(Some(solve(INPUT).to_string().into_boxed_str()))
        } else {
            Ok(Some(solve_part2(INPUT).to_string().into_boxed_str()))
        }
    }
}

fn solve(input: &str) -> u64 {
    let ops: Vec<_> = input.split_whitespace().map(Op::from_str).collect();

    fn new_layer_from_previous(ops: &[Op], prev: &[HashSet<u64>]) -> HashSet<u64> {
        apply_ops_to_nums(ops, prev.iter().flat_map(|layer| layer.iter()), |n| {
            prev.iter().all(|layer| !layer.contains(n))
        })
    }

    let mut layers = vec![HashSet::from([0])];

    for _ in 1..=3 {
        let layer = new_layer_from_previous(&ops, &layers);
        layers.push(layer);
    }

    layers.iter().flat_map(|layer| layer.iter()).sum::<u64>()
}

fn solve_part2(input: &str) -> u64 {
    let ops: Vec<_> = input.split_whitespace().map(Op::from_str).collect();

    let mut numbers = HashSet::from([0u64]);
    extend_numbers(&ops, &mut numbers);

    numbers.iter().sum()
}

enum Op {
    Add(u8),
    Mult(u8),
    Div(u8),
    Map((u8, u8)),
    Oct,
    Del,
}

impl Op {
    fn from_str(s: &str) -> Self {
        match s.as_bytes() {
            [b'[', c, b']'] => Self::Add(digit(c)),
            [b'[', b'*', c, b']'] => Self::Mult(digit(c)),
            [b'[', b'/', c, b']'] => Self::Div(digit(c)),
            [b'[', c1, b'-', b'>', c2, b']'] => Self::Map((digit(c1), digit(c2))),
            b"[oct]" => Self::Oct,
            b"[bksp]" => Self::Del,
            _ => panic!("Not recognized pattern: {s}"),
        }
    }

    fn apply(&self, n: u64) -> u64 {
        match self {
            Op::Add(d) => n * 10 + *d as u64,
            Op::Mult(d) => n * *d as u64,
            Op::Div(d) => n / *d as u64,
            Op::Map((from, to)) => n
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse::<u64>()
                .unwrap(),
            Op::Oct => format!("{n:o}").parse().unwrap(),
            Op::Del => n / 10,
        }
    }
}

fn apply_ops_to_nums<'a, F>(
    operations: &[Op],
    numbers: impl Iterator<Item = &'a u64>,
    filter: F,
) -> HashSet<u64>
where
    F: FnMut(&u64) -> bool,
{
    iproduct!(numbers, operations)
        .map(|(n, op)| op.apply(*n))
        .filter(filter)
        .collect()
}

fn extend_numbers(ops: &[Op], numbers: &mut HashSet<u64>) {
    loop {
        let new_nums =
            apply_ops_to_nums(ops, numbers.iter(), |n| *n < 10_000 && !numbers.contains(n));
        if new_nums.is_empty() {
            break;
        }
        numbers.extend(new_nums.iter());
    }
}

fn digit(byte: &u8) -> u8 {
    byte - b'0'
}

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLE: &str = include_str!("example.txt");

    #[test]
    fn test_op() {
        assert_eq!(18, Op::from_str("[8]").apply(1));
        assert_eq!(11, Op::from_str("[oct]").apply(9));
        assert_eq!(1, Op::from_str("[bksp]").apply(13));
        assert_eq!(143444, Op::from_str("[2->4]").apply(123424));
    }

    #[test]
    fn test_solve() {
        assert_eq!(4268, solve(EXAMPLE));
    }

    #[test]
    fn test_solve_part2() {
        assert_eq!(35332647, solve_part2(EXAMPLE));
    }
}
