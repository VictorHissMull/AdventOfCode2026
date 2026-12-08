use crate::solution;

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
    Ok(find_pw("rvjqnghc", 1239, 16).into())
}

fn solve_part2() -> Result<Box<str>, Box<dyn std::error::Error>> {
    Ok(find_pw("rvjqnghc", 1239, 16 + 100_000_000_000_000).into())
}

fn gen_string(seed: &str, l: usize) -> String {
    let mut s = seed.to_string();
    let mut i = 0usize;

    while s.len() < l {
        let a: String = s[i..=2*i].chars().rev().collect();
        s.push_str(&a);
        i += 1;
    }
    s
}

fn find_pw(seed: &str, start: usize, pw_len: usize) -> String {
    let s = gen_string(seed, start + pw_len);
    s[start - 1..start - 1 + pw_len].to_string()
}

// fn solve_part2(input: &str) -> Result<Box<str>, Box<dyn std::error::Error>> {
//     Ok(INPUT.into())
// }

#[cfg(test)]
mod test {
    use super::*;

       #[test]
    fn test_gen_string() {
        let seed = "abcde";
        let expected = "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc".to_string();

        assert_eq!(expected, gen_string(seed, 68));
    }

    #[test]
    fn test_find_pw() {
        let seed = "abcde";
        let expected = "dceacbed".to_string();

        assert_eq!(expected, find_pw(seed, 60, 8));
    }

        #[test]
    fn test_find_pw_part2() {
        let seed = "abcde";
        let expected = "edebcaac".to_string();

        assert_eq!(expected, find_pw(seed, 60 + 100_000_000_000_000, 8));
    }
}
