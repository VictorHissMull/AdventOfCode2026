use std::ops::Index;

use crate::solution;

static INPUT: &'static str = include_str!("input.txt");

pub struct Day {}

impl solution::Solution for Day {
    fn get_solution(&self, partone: bool) -> Result<Option<Box<str>>, Box<dyn std::error::Error>> {
        if partone {
            Ok(Some(solution(INPUT).to_string().into()))
        } else {
            Ok(None)
            // solution2(INPUT)
        }
    }
}

fn solution(input: &str) -> u64 {
    let chars: Vec<char> = input.chars().collect();
    let mut total = cost('r', *chars.first().unwrap());

    for i in 0..chars.len() - 1 {
        total += cost(chars[i], chars[i + 1]);
    }
    total
}

static WAYPOINTS: &'static str = "roygbvroygbv";

fn cost(current: char, next: char) -> u64 {
    let l1 = WAYPOINTS.find(current).unwrap();
    let l2 = WAYPOINTS[l1 + 1..].find(next).unwrap() + l1 + 1;
    l2 as u64 - l1 as u64
}

#[cfg(test)]
mod test {
    use super::*;

    static PRG1: &'static str = "obbvb";
    static PRG2: &'static str = "roygbv";
    static PRG3: &'static str = "vbgyor";
    static PRG4: &'static str = "vvvvvv";

    #[test]
    fn test_solution() {
        assert_eq!(16, solution(PRG1));
        assert_eq!(11, solution(PRG2));
        assert_eq!(30, solution(PRG3));
        assert_eq!(35, solution(PRG4));
    }
}
