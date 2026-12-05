use std::collections::HashSet;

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
    let ops: Vec<_> = input.split_whitespace().map(str::as_bytes).collect();

    let layer1 = get_numbers(&ops, &HashSet::from([0u64]));
    let layer2 = get_numbers(&ops, &layer1);
    let layer12 = {
        let mut layer12 = layer2.clone();
        layer12.extend(layer1.clone());
        layer12
    };
    let layer3 = get_numbers(&ops, &layer12);

    layer1
        .iter()
        .chain(layer2.iter())
        .chain(layer3.iter())
        .sum::<u64>()
}

fn solve_part2(input: &str) -> u64 {
    let ops: Vec<_> = input.split_whitespace().map(str::as_bytes).collect();

    let mut numbers = HashSet::from([0u64]);
    extend_numbers(&ops, &mut numbers);

    numbers.iter().sum()
}

fn get_numbers(operations: &[&[u8]], numbers: &HashSet<u64>) -> HashSet<u64> {
    numbers
        .iter()
        .flat_map(|n| operations.iter().map(|op| perform_op(op, *n)))
        .filter(|n| !numbers.contains(n))
        .collect()
}

fn extend_numbers(operations: &[&[u8]], numbers: &mut HashSet<u64>) {
    loop {
        let new_nums: HashSet<_> = numbers
            .iter()
            .flat_map(|n| operations.iter().map(|op| perform_op(op, *n)))
            .filter(|n| !numbers.contains(n))
            .filter(|n| *n < 10_000)
            .collect();
        if new_nums.is_empty() {
            break;
        }
        numbers.extend(new_nums.iter());
    }
}

fn perform_op(op: &[u8], num: u64) -> u64 {
    // Too lazy to fix the subtraction by b'0' == 48u8
    match op {
        [b'[', c, b']'] => num * 10 + (*c - 48) as u64,
        [b'[', b'*', c, b']'] => num * (*c - 48) as u64,
        [b'[', b'/', c, b']'] => num / (*c - 48) as u64,
        [b'[', c1, b'-', b'>', c2, b']'] => {
            let mut bs = num.to_string().into_bytes();
            for c in &mut bs {
                if c == c1 {
                    *c = *c2;
                }
            }
            str::from_utf8(&bs).unwrap().parse().unwrap()
        }
        b"[oct]" => format!("{num:o}").parse().unwrap(),
        b"[bksp]" => num / 10,
        _ => panic!("Not recognized pattern: {:?}", str::from_utf8(op)),
    }
}

// fn solve_part2(input: &str) -> Result<Box<str>, Box<dyn std::error::Error>> {
//     Ok(INPUT.into())
// }

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLE: &str = include_str!("example.txt");

    #[test]
    fn test_perform_op() {
        assert_eq!(18, perform_op("[8]".as_bytes(), 1));
        assert_eq!(11, perform_op("[oct]".as_bytes(), 9));
        assert_eq!(1, perform_op("[bksp]".as_bytes(), 13));
        assert_eq!(143444, perform_op("[2->4]".as_bytes(), 123424));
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
