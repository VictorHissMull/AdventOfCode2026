use itertools::Update;

use crate::solution;

use std::fmt::Write;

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
type DistGrid = advent_of_code_2026::Grid<i64>;

fn solve(input: &str) -> Result<Box<str>, Box<dyn std::error::Error>> {
    let input = r#"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################"#;

    let mut output = String::new();

    writeln!(output);

    let mut grid = Grid::from_ascii_str(input);

    writeln!(output, "{}", grid.from_ascii_to_string());

    let mut dgrid = {
        let defaults = vec![100; grid.width() * grid.height()];
        DistGrid::new(grid.width(), defaults)
    };

    let robots: Vec<(usize, usize)> = grid
        .iter_pos()
        .filter_map(|(p, ch)| if *ch == b'@' { Some(p) } else { None })
        .collect();

    writeln!(output);

    writeln!(output, "{robots:?}");

    let mut step = 1;
    let mut tiles = robots;

    while !tiles.is_empty() {
        tiles = tiles
            .into_iter()
            .flat_map(|tile| find_next_tiles(&grid, tile))
            .collect();
        for &(i, j) in &tiles {
            grid[i][j] = b'x';
            dgrid[i][j] = step;
        }
        step += 1;
        writeln!(output);
        writeln!(output, "{}", grid.from_ascii_to_string());
    }

    writeln!(output);

    writeln!(output, "{}", dgrid.to_string());

    Ok(output.into_boxed_str())
}

fn find_next_tiles(grid: &Grid, p: (usize, usize)) -> Vec<(usize, usize)> {
    let mut tiles = Vec::new();
    for d in DIRECTIONS {
        if let Some(q) = d.neighbour_pos_of(p) {
            let ch = grid.get(q);
            if let Some(ch) = ch
                && b'.' == *ch
            {
                tiles.push(q);
            }
        }
    }
    tiles
}

fn path_length(grid: &Grid, start: (usize, usize)) {
    unimplemented!()
}

enum Direction {
    Right,
    Up,
    Left,
    Down,
}

const DIRECTIONS: [Direction; 4] = [
    Direction::Right,
    Direction::Up,
    Direction::Left,
    Direction::Down,
];

impl Direction {
    fn neighbour_pos_of(&self, p: (usize, usize)) -> Option<(usize, usize)> {
        match self {
            Self::Right => Some((p.0, p.1 + 1)),
            Self::Up => p.0.checked_sub(1).map(|p0| (p0, p.1)),
            Self::Left => p.1.checked_sub(1).map(|p1| (p.0, p1)),
            Self::Down => Some((p.0 + 1, p.1)),
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLE: &str = include_str!("example.txt");

    // #[test]
    // fn test_solve() {
    //     assert_eq!(EXAMPLE_ANSWER, solve(EXAMPLE).unwrap().as_ref());
    // }
}
