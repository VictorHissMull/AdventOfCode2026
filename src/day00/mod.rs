use crate::solution;

static INPUT: &'static str = include_str!("input.txt");

pub struct Day {}

impl solution::Solution for Day {
    fn get_solution(&self, partone: bool) -> Result<Option<Box<str>>, Box<dyn std::error::Error>> {
        if partone {
            Ok(Some(solve(INPUT)?))
        } else {
            // Ok(Some(solve_part2(INPUT)))

            Ok(None)
        }
    }
}

fn solve(input: &str) -> Result<Box<str>, Box<dyn std::error::Error>> {
    Ok(input.into()) // Replace by actual solution
}

// fn solve_part2(input: &str) -> Result<Box<str>, Box<dyn std::error::Error>> {
//     Ok(INPUT.into())
// }

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLE: &'static str = include_str!("example.txt");
    static EXAMPLE_ANSWER: &'static str = include_str!("example_answer.txt");

    #[test]
    fn test_solve() {
        assert_eq!(EXAMPLE_ANSWER, solve(EXAMPLE).unwrap().as_ref());
    }
}
