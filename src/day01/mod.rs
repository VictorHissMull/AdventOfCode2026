use std::collections::HashMap;

use crate::solution;

static INPUT: &'static str = include_str!("input.txt");

pub struct Day {}

impl solution::Solution for Day {
    fn get_solution(&self, partone: bool) -> Result<Option<Box<str>>, Box<dyn std::error::Error>> {
        if partone {
            Ok(Some(solution(INPUT)?))
        } else {
            Ok(Some(solution2(INPUT)?))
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

    static EXAMPLE: &'static str = include_str!("example.txt");
    static EXAMPLE_ANSWER: &'static str = include_str!("example_answer.txt");

    #[test]
    fn test_solution() {
        assert_eq!(EXAMPLE_ANSWER, solution(EXAMPLE).unwrap().as_ref());
    }
}
