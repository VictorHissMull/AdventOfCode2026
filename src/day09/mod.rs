use crate::solution;

static INPUT: &str = include_str!("input.txt");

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

type Grid = advent_of_code_2026::Grid<u8>;

enum Direction {
    Right,
    Up,
    Left,
    Down,
}

fn connecting_directions(c: u8) -> Vec<Direction> {
    match c {
        b'#' => vec![],
        b'.' => vec![
            Direction::Right,
            Direction::Up,
            Direction::Left,
            Direction::Down,
        ],
        b'|' => vec![Direction::Up, Direction::Down],
        b'-' => vec![Direction::Left, Direction::Right],
        b'F' => vec![Direction::Right, Direction::Down],
        b'L' => vec![Direction::Right, Direction::Up],
        b'J' => vec![Direction::Left, Direction::Up],
        _ => panic!("Unrecognized symbol {c}"),
    }
}

fn determine_connection_directions(grid: &Grid, r: usize, c: usize) {
    unimplemented!()
}

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLE: &str = include_str!("example.txt");
    static EXAMPLE_ANSWER: &str = include_str!("example_answer.txt");

    #[test]
    fn test_solve() {
        assert_eq!(EXAMPLE_ANSWER, solve(EXAMPLE).unwrap().as_ref());
    }
}
