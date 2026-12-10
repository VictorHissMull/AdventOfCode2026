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

type Grid = advent_of_code_2026::Grid<u8>;

fn solve(input: &str) -> Result<Box<str>, Box<dyn std::error::Error>> {
    let grid = Grid::from_ascii_str(
        r#"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################"#,
    );

    Ok(input.into()) // Replace by actual solution
}

// fn apply_dijkstra_step(grid: &mut Grid);

// fn solve_part2(input: &str) -> Result<Box<str>, Box<dyn std::error::Error>> {
//     Ok(INPUT.into())
// }

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLE: &str = include_str!("example.txt");

    // #[test]
    // fn test_solve() {
    //     assert_eq!(EXAMPLE_ANSWER, solve(EXAMPLE).unwrap().as_ref());
    // }
}
