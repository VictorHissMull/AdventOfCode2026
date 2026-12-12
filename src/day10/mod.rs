use crate::{
    day10::SearchResult::{NextTiles, Shelter},
    solution,
};

static INPUT: &str = include_str!("input.txt");

pub struct Day {}

impl solution::Solution for Day {
    fn get_solution(&self, partone: bool) -> Result<Option<Box<str>>, Box<dyn std::error::Error>> {
        if partone {
            Ok(Some(solve(INPUT).to_string().into_boxed_str()))
        } else {
            // Ok(Some(solve_part2(INPUT)))

            Ok(None)
        }
    }
}

type Grid = advent_of_code_2026::Grid<u8>;

fn solve(input: &str) -> i128 {
    let grid_strings: Vec<_> = input.split("\n\n").collect();

    let mut mult = 1i128;

    for input in &grid_strings {
        let mut grid = Grid::from_ascii_str(input);

        let robots: Vec<(usize, usize)> = grid
            .iter_pos()
            .filter_map(|(p, ch)| if *ch == b'@' { Some(p) } else { None })
            .collect();

        let pathlengths: Vec<i32> = robots.iter().map(|p| path_length(&mut grid, *p)).collect();

        mult *= pathlengths.iter().sum::<i32>() as i128;
    }
    mult
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum SearchResult {
    NextTiles(Vec<(usize, usize)>),
    Shelter((usize, usize)),
}

fn find_next_tiles(grid: &Grid, p: (usize, usize)) -> SearchResult {
    let mut tiles = Vec::new();
    for d in DIRECTIONS {
        if let Some(q) = d.neighbour_pos_of(p)
            && let Some(ch) = grid.get(q)
        {
            match *ch {
                b'.' => {
                    tiles.push(q);
                }
                b'S' => return Shelter(q),
                _ => {}
            }
        }
    }
    NextTiles(tiles)
}

fn path_length(grid: &mut Grid, start: (usize, usize)) -> i32 {
    let mut tiles: Vec<(usize, usize)> = vec![start];
    let mut step = 1;

    loop {
        let mut new_tiles = Vec::new();
        for tile in tiles {
            let tiles = match find_next_tiles(grid, tile) {
                Shelter(_) => return step,
                NextTiles(tiles) => tiles,
            };
            new_tiles.extend_from_slice(&tiles);
        }
        tiles = new_tiles;

        for &(i, j) in &tiles {
            grid[i][j] = b'x';
        }
        step += 1;
    }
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

    #[test]
    fn test_solve() {
        assert_eq!(48384, solve(EXAMPLE));
    }
}
