use itertools::iproduct;

use crate::solution;

static INPUT: &str = include_str!("input.txt");

pub struct Day {}

impl solution::Solution for Day {
    fn get_solution(&self, partone: bool) -> Result<Option<Box<str>>, Box<dyn std::error::Error>> {
        if partone {
            Ok(Some(solve(INPUT).to_string().into()))
        } else {
            // Ok(Some(solve_part2(INPUT)))

            Ok(None)
        }
    }
}

fn solve(input: &str) -> u128 {
    let mut grid = Grid::from_ascii_str(input);
    while !put_in_traces_single_scan(&mut grid).is_empty() {}

    iproduct!(0..grid.height(), 0..grid.width())
        .map(|p| (p, *grid.get(p).unwrap()))
        .filter(|(_, ch)| !b".#".contains(ch))
        .map(printtime)
        .sum::<u128>()
}

fn printtime(((i, j), ch): ((usize, usize), u8)) -> u128 {
    let base = match ch {
        b'|' => 2,
        b'-' => 3,
        b'F' => 5,
        b'7' => 7,
        b'L' => 11,
        b'J' => 13,
        _ => panic!("No printtime for char {}", char::from(ch)),
    };

    base * (1 + i as u128 + 1000 * j as u128)
}

// fn solve_part2(input: &str) -> Result<Box<str>, Box<dyn std::error::Error>> {
//     Ok(INPUT.into())
// }

type Grid = advent_of_code_2026::Grid<u8>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Direction {
    Right,
    Up,
    Left,
    Down,
}

impl Direction {
    fn opposite(&self) -> Self {
        match self {
            Self::Right => Self::Left,
            Self::Up => Self::Down,
            Self::Left => Self::Right,
            Self::Down => Self::Up,
        }
    }
}

fn neighbour_in_dir(grid: &Grid, p: (usize, usize), d: Direction) -> Option<u8> {
    let p_other = match d {
        Direction::Right => (p.0, p.1 + 1),
        Direction::Up => {
            if p.0 == 0 {
                return None;
            } else {
                (p.0 - 1, p.1)
            }
        }
        Direction::Left => {
            if p.1 == 0 {
                return None;
            } else {
                (p.0, p.1 - 1)
            }
        }
        Direction::Down => (p.0 + 1, p.1),
    };

    grid.get(p_other).cloned()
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
        b'7' => vec![Direction::Left, Direction::Down],
        _ => panic!("Unrecognized symbol {c}"),
    }
}

fn possible_connecting_directions(grid: &Grid, r: usize, c: usize) -> Vec<(Direction, u8)> {
    let p = (r, c);
    let mut dirs = Vec::with_capacity(4);
    for d in [
        Direction::Right,
        Direction::Up,
        Direction::Left,
        Direction::Down,
    ] {
        let ch = neighbour_in_dir(grid, p, d);
        if let Some(ch) = ch
            && connecting_directions(ch).contains(&d.opposite())
        {
            dirs.push((d, ch));
        }
    }
    dirs
}

fn char_from_two_dirs(mut dirs: [Direction; 2]) -> u8 {
    dirs.sort();
    let [d1, d2] = dirs;

    match d1 {
        Direction::Right => match d2 {
            Direction::Up => b'L',
            Direction::Left => b'-',
            Direction::Down => b'F',
            _ => panic!("Bad combination"),
        },
        Direction::Up => match d2 {
            Direction::Left => b'J',
            Direction::Down => b'|',
            _ => panic!("Bad combination"),
        },
        Direction::Left => match d2 {
            Direction::Down => b'7',
            _ => panic!("Bad combination"),
        },
        _ => panic!("Bad combination"),
    }
}

fn put_in_traces_single_scan(grid: &mut Grid) -> Vec<((usize, usize), u8)> {
    let mut traces = Vec::new();
    for (i, j) in iproduct!(0..grid.height(), 0..grid.width()) {
        if grid[i][j] != b'.' {
            continue;
        }

        let mut connections = possible_connecting_directions(grid, i, j);
        // println!(
        //     "At ({}, {}) char {} possible connections: {:?}",
        //     i,
        //     j,
        //     char::from(grid[i][j]),
        //     connections
        // );

        if connections.len() == 2 {
            let (d1, _) = connections[0];
            let (d2, _) = connections[1];
            let ch = char_from_two_dirs([d1, d2]);
            traces.push(((i, j), ch));

            // println!("Putting in {}", char::from(ch));
        } else {
            connections.retain(|(_, ch)| *ch != b'.');
            // println!(
            //     "At ({}, {}) char {} required connections: {:?}",
            //     i,
            //     j,
            //     char::from(grid[i][j]),
            //     connections
            // );
            if connections.len() == 2 {
                let (d1, _) = connections[0];
                let (d2, _) = connections[1];
                let ch = char_from_two_dirs([d1, d2]);
                traces.push(((i, j), ch));

                // println!("Putting in {}", char::from(ch));
            }
        }
    }

    for ((i, j), ch) in traces.iter().copied() {
        *grid.get_mut_unchecked((i, j)) = ch;
    }

    traces
}

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLE: &str = include_str!("example.txt");
    static EXAMPLE_ANSWER: &str = include_str!("example_answer.txt");

    #[test]
    fn test_putin_traces() {
        let mut grid = Grid::from_ascii_str(EXAMPLE);

        while !put_in_traces_single_scan(&mut grid).is_empty() {}

        assert_eq!(
            EXAMPLE_ANSWER.to_string().trim(),
            grid.from_ascii_to_string().trim()
        );
    }

    #[test]
    fn test_solve() {
        let input = r#"..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
.........."#;

        assert_eq!(1853455, solve(input));
    }
}
