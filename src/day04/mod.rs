use crate::solution;

static INPUT: &'static str = include_str!("input.txt");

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

fn solve(input: &str) -> usize {
    input.lines().map(count_smallest_instruction).sum()
}

fn count_smallest_instruction(barcode: &str) -> usize {
    for l in 1..barcode.len() {
        if has_solution_of_length(barcode, l) {
            return l;
        }
    }
    barcode.len()
}

fn has_solution_of_length(barcode: &str, length: usize) -> bool {
    for i in 0..length {
        let mut it = barcode.chars().skip(i).step_by(length);
        let mut cur = it.next().unwrap();

        for c in it {
            match (cur, c) {
                ('?', c) => cur = c,
                (_, '?') => {}
                (cur, c) if cur != c => return false,
                _ => {}
            }
        }
    }
    true
}

fn solve_part2(input: &str) -> usize {
    let mut input = input.to_owned();
    input.retain(|c| !c.is_whitespace());
    count_smallest_instruction(&input)
}

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLE: &'static str = include_str!("example.txt");
    static EXAMPLE2: &'static str = include_str!("example2.txt");

    #[test]
    fn test_solve() {
        assert_eq!(16, solve(EXAMPLE));
    }

    #[test]
    fn test_solve_part2() {
        assert_eq!(16, solve_part2(EXAMPLE2));
    }
}
