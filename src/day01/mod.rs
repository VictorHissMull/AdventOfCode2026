use std::collections::HashMap;

use crate::solution;

static INPUT: &'static str = include_str!("input.txt");

pub struct Day01 {}

impl solution::Solution for Day01 {
    fn get_solution(&self, part_two: bool) -> Result<Box<str>, Box<dyn std::error::Error>> {
        if !part_two {
            solution(INPUT)
        } else {
            solution2(INPUT)
        }
    }
}

fn solution(input: &str) -> Result<Box<str>, Box<dyn std::error::Error>> {
    let nums: Vec<u32> = input.lines().filter_map(|s| s.parse().ok()).collect();

    let mut fmap = HashMap::<u32, u64>::new();

    for n in nums {
        *fmap.entry(n).or_insert(0) += 1;
    }

    let mut counts: Vec<_> = fmap.into_iter().collect();

    counts.sort_by(|(_, counta), (_, countb)| countb.cmp(counta));

    let prod: u64 = counts.iter().take(3).map(|(n, _)| *n as u64).product();

    Ok(format!("{prod}").into_boxed_str())
}

fn solution2(input: &str) -> Result<Box<str>, Box<dyn std::error::Error>> {
    let nums: Vec<u32> = input.lines().filter_map(|s| s.parse().ok()).collect();

    let mut fmap = HashMap::<u32, u64>::new();

    for n in nums {
        *fmap.entry(n).or_insert(0) += 1;
    }

    let mut counts: Vec<_> = fmap.into_iter().collect();

    counts.sort_by(|(_, counta), (_, countb)| counta.cmp(countb));

    let prod: u64 = counts.iter().take(3).map(|(n, _)| *n as u64).product();

    Ok(format!("{prod}").into_boxed_str())
}

#[cfg(test)]
mod test {
    use super::*;

    static TEST: &'static str = include_str!("test.txt");
    static TESTANS: &'static str = include_str!("testans.txt");

    #[test]
    fn test_solution() {
        assert_eq!(TESTANS, solution(TEST).unwrap().as_ref());
    }
}
