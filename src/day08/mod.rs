use crate::solution;
use crate::tracing::prelude::*;

pub struct Day {}

impl solution::Solution for Day {
    fn get_solution(&self, partone: bool) -> Result<Option<Box<str>>, Box<dyn std::error::Error>> {
        if partone {
            Ok(Some(solve()?))
        } else {
            Ok(Some(solve_part2()?))
        }
    }
}

fn solve() -> Result<Box<str>, Box<dyn std::error::Error>> {
    Ok(find_pw_naive("rvjqnghc", 1239, 16).into())
}

fn solve_part2() -> Result<Box<str>, Box<dyn std::error::Error>> {
    Ok(find_pw("rvjqnghc", 1239 + 100_000_000_000_000, 16).into())
}

fn gen_string(seed: &str, l: usize) -> String {
    let mut s = seed.to_string();
    let mut i = 0usize;

    while s.len() < l {
        let a: String = s[i..=2 * i].chars().rev().collect();
        s.push_str(&a);
        i += 1;
    }
    s
}

fn find_pw_naive(seed: &str, start: usize, pw_len: usize) -> String {
    let s = gen_string(seed, start + pw_len);
    s[start - 1..start - 1 + pw_len].to_string()
}

fn find_pw(seed: &str, start: usize, pw_len: usize) -> String {
    (start..start + pw_len)
        .map(|loc| char_at_loc(seed, loc))
        .collect()
}

/// Equivalent to `seed_len + 1 + 2 + ... + N`
fn gen_string_len(seed_len: usize, step: usize) -> usize {
    seed_len + step * (step + 1) / 2
}

/// `target` is `1`-indexed
#[trace(ret)]
fn first_step_containing_target(seed_len: usize, target: usize) -> usize {
    let root_of_determinant = f32::sqrt(1f32 + 8f32 * (target - seed_len) as f32);
    ((root_of_determinant - 1.0) / 2.0).ceil() as usize
}

/// `loc` is of the form `loc = L(n) + i`,
/// where `L(n)` is the length of the generated string,
/// so `char` at `loc` is equal to `char` at `2 * n - 1 - i`.
fn find_a_prev_loc_with_same_char(seed_len: usize, loc: usize) -> usize {
    let n = first_step_containing_target(seed_len, loc) - 1;
    let i = loc - gen_string_len(seed_len, n);
    2 * (n + 1) - i
}

fn char_at_loc(seed: &str, mut loc: usize) -> char {
    while loc > seed.len() {
        // println!("loc: {loc}");
        loc = find_a_prev_loc_with_same_char(seed.len(), loc);
    }
    seed.chars().nth(loc - 1).unwrap()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_gen_string() {
        let seed = "abcde";
        let expected =
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc".to_string();

        assert_eq!(expected, gen_string(seed, 68));
    }

    #[test]
    fn test_find_pw_part1() {
        let seed = "abcde";
        let expected = "dceacbed".to_string();

        assert_eq!(expected, find_pw_naive(seed, 60, 8));
    }

    #[test]
    fn test_first_step_containing_target() {
        let seed_len = 5;

        assert_eq!(0, first_step_containing_target(seed_len, 5));
        assert_eq!(1, first_step_containing_target(seed_len, 6));
        assert_eq!(2, first_step_containing_target(seed_len, 7));
        assert_eq!(2, first_step_containing_target(seed_len, 8));
        assert_eq!(3, first_step_containing_target(seed_len, 9));
    }

    #[test]
    fn test_find_a_prev_loc_with_same_char() {
        let seed_len = 5;

        assert_eq!(1, find_a_prev_loc_with_same_char(seed_len, 6));
        assert_eq!(3, find_a_prev_loc_with_same_char(seed_len, 7));
        assert_eq!(2, find_a_prev_loc_with_same_char(seed_len, 8));
        assert_eq!(5, find_a_prev_loc_with_same_char(seed_len, 9));
        assert_eq!(4, find_a_prev_loc_with_same_char(seed_len, 10));
        assert_eq!(3, find_a_prev_loc_with_same_char(seed_len, 11));
    }

    #[test]
    fn test_char_at_loc() {
        let seed = "abcde";
        let steps = 11;
        let gen_s = gen_string(seed, steps);

        for loc in 1..=gen_s.len() {
            assert_eq!(gen_s.chars().nth(loc - 1).unwrap(), char_at_loc(seed, loc));
        }
    }

    #[test]
    fn test_find_pw_part2() {
        let seed = "abcde";
        let expected = "dceacbed".to_string();

        assert_eq!(expected, find_pw(seed, 60, 8));
    }

    #[test]
    fn test_find_pw_part2_w_part1_ans() {
        let seed = "rvjqnghc";
        let expected = "qrchgnvjnqjhgnqr".to_string();

        assert_eq!(expected, find_pw(seed, 1239, 16));
    }

    #[test]
    fn test_find_pw_part2_long() {
        let seed = "abcde";
        let expected = "edebcaac".to_string();

        assert_eq!(expected, find_pw(seed, 60 + 100_000_000_000_000, 8));
    }
}
