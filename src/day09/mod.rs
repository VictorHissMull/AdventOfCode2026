use core::fmt;
use itertools::{Either, Itertools, iproduct};
use std::fmt::{Display, write};
use tracing::{debug, info};

use crate::{
    day09::FollowResult::{FoundDmgTrace, HitStart, HitStop},
    solution,
};

static INPUT: &str = include_str!("input.txt");

pub struct Day {}

impl solution::Solution for Day {
    fn get_solution(&self, partone: bool) -> Result<Option<Box<str>>, Box<dyn std::error::Error>> {
        if partone {
            Ok(Some(solve(INPUT).to_string().into()))
        } else {
            Ok(Some(solve_part2(INPUT).to_string().into()))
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

fn solve_part2(input: &str) -> u128 {
    let mut grid = Grid::from_ascii_str(input);

    repair_traces(&mut grid);

    iproduct!(0..grid.height(), 0..grid.width())
        .map(|p| (p, *grid.get(p).unwrap()))
        .filter(|(_, ch)| !b".#".contains(ch))
        .map(printtime)
        .sum::<u128>()
}

type Grid = crate::grid::Grid<u8>;
type Pos = (usize, usize);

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Choice(Pos, Direction, u8);

impl Choice {
    fn new(p: Pos, d: Direction, ch: u8) -> Self {
        Self { 0: p, 1: d, 2: ch }
    }
}

impl Display for Choice {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({:?}, {:?}, {})", self.0, self.1, char::from(self.2))
    }
}

fn neighbour_in_dir(grid: &Grid, p: (usize, usize), d: Direction) -> Option<((usize, usize), u8)> {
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

    grid.get(p_other).map(|&ch| (p_other, ch))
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
        c => panic!("Unrecognized symbol {}: \'{}\'", c, char::from(c)),
    }
}

/// Returns directions that position `p` might connect to with the found
/// trace in that direcion.
fn possible_connecting_directions(grid: &Grid, p: (usize, usize)) -> Vec<(Direction, u8)> {
    let mut dirs = Vec::with_capacity(4);
    for d in [
        Direction::Right,
        Direction::Up,
        Direction::Left,
        Direction::Down,
    ] {
        let result = neighbour_in_dir(grid, p, d);
        if let Some((_, ch)) = result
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

        let mut connections = possible_connecting_directions(grid, (i, j));

        if connections.len() == 2 {
            let (d1, _) = connections[0];
            let (d2, _) = connections[1];
            let ch = char_from_two_dirs([d1, d2]);
            traces.push(((i, j), ch));
        } else {
            connections.retain(|(_, ch)| *ch != b'.');
            if connections.len() == 2 {
                let (d1, _) = connections[0];
                let (d2, _) = connections[1];
                let ch = char_from_two_dirs([d1, d2]);
                traces.push(((i, j), ch));
            }
        }
    }

    for ((i, j), ch) in traces.iter().copied() {
        *grid.get_mut_unchecked((i, j)) = ch;
    }

    traces
}

fn repair_traces(grid: &mut Grid) {
    // part 1 pass
    while !put_in_traces_single_scan(grid).is_empty() {}

    let mut dmg_traces_count = grid.iter().filter(|&&ch| ch == b'.').count();

    // find a start
    let (start, ch) = grid
        .iter_pos()
        .find_map(|(p, &ch)| {
            if ch != b'#' && ch != b'.' {
                Some((p, ch))
            } else {
                None
            }
        })
        .unwrap();

    let d = *connecting_directions(ch).first().unwrap();

    debug!("Start {start:?} going {d:?}");

    // Stack of choices of trace picked containing: position, direction, trace
    let mut stack = Vec::<Choice>::new();
    if let FoundDmgTrace(p, d) = follow_traces(grid, start, d, start) {
        determine_choices(grid, p, d.opposite(), &mut stack);
    } else {
        panic!("Already solved???");
    }

    let mut step = 0u128;
    while let Some(&Choice { 0: p, 1: d, 2: ch }) = stack.last() {
        step += 1;

        if step.is_multiple_of(10_000) {
            info!("{}", dmg_traces_count);
            info!("grid at step {:<4}:\n{}", step, grid.from_ascii_to_string());
        }

        *grid.get_mut_unchecked(p) = ch;
        dmg_traces_count -= 1;

        debug!("stack: [{}]", stack.iter().join(", "));
        debug!("grid:\n{}", grid.from_ascii_to_string());

        match follow_traces(grid, p, d, start) {
            FoundDmgTrace(p, d) => {
                if 0 == determine_choices(grid, p, d.opposite(), &mut stack) {
                    // No choice so no solution
                    dmg_traces_count += pop_traces_and_reset_on_grid(grid, &mut stack);
                }
            }
            HitStart | HitStop => {
                if dmg_traces_count == 0 {
                    return;
                }
                dmg_traces_count += pop_traces_and_reset_on_grid(grid, &mut stack);
            }
        };
    }

    panic!("No solution");
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FollowResult {
    FoundDmgTrace((usize, usize), Direction),
    HitStart,
    HitStop,
}

/// Returns `None` if we hit position `stop` or `start`.
fn follow_traces(
    grid: &Grid,
    start: (usize, usize),
    mut direction: Direction,
    stop: (usize, usize),
) -> FollowResult {
    let mut cur = start;
    let mut ch;

    loop {
        (cur, ch) = neighbour_in_dir(grid, cur, direction).unwrap();

        if ch == b'.' {
            return FoundDmgTrace(cur, direction);
        }
        if cur == stop {
            return HitStop;
        }
        if cur == start {
            return HitStart;
        }

        // find next direction
        direction = *connecting_directions(ch)
            .iter()
            .find(|&&d| d != direction.opposite())
            .unwrap();
    }
}

/// Pushes to the stack of choices. Returns the number of choices found.
fn determine_choices(grid: &Grid, p: Pos, from: Direction, stack: &mut Vec<Choice>) -> usize {
    let (required_connections, rest): (Vec<Choice>, Vec<Choice>) =
        possible_connecting_directions(grid, p)
            .into_iter()
            .filter(|&(to, _)| to != from)
            .partition_map(|(to, to_trace)| {
                let ch = char_from_two_dirs([from, to]);
                if to_trace == b'.' {
                    Either::Right(Choice::new(p, to, ch))
                } else {
                    Either::Left(Choice::new(p, to, ch))
                }
            });

    debug!(
        "Found connections:\nRequired: {}\nRest:     {}",
        required_connections.iter().join(", "),
        rest.iter().join(", ")
    );

    let choices_count;
    if required_connections.is_empty() {
        choices_count = rest.len();
        stack.extend(rest);
    } else {
        choices_count = required_connections.len();
        stack.extend(required_connections);
    }
    choices_count
}

/// Pops traces from the stack and resets them on the grid.
/// This is done untill we encounter an actual choice we made on the stack,
/// i.e. choices with the same position back-to-back on the stack.
///
/// Returns the number of traces popped and reset on the grid.
fn pop_traces_and_reset_on_grid(grid: &mut Grid, stack: &mut Vec<Choice>) -> usize {
    let mut choice = stack.pop().unwrap();
    let mut p = choice.0;

    debug!("Resetting {}", choice);

    *grid.get_mut_unchecked(p) = b'.';
    let mut count = 1;

    while let Choice { 0: pp, .. } = *stack.last().unwrap()
        && pp != p
    {
        choice = stack.pop().unwrap();
        p = choice.0;

        debug!("Also resetting {}", choice);

        *grid.get_mut_unchecked(p) = b'.';
        count += 1;
    }
    count
}

#[cfg(test)]
mod test {
    use super::Direction::*;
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

    #[test]
    fn test_follow_traces() {
        let input = r#"F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ"#;
        let grid = Grid::from_ascii_str(input);

        assert_eq!(
            FoundDmgTrace((1, 1), Right),
            follow_traces(&grid, (0, 0), Down, (5, 5))
        );
        assert_eq!(
            FoundDmgTrace((1, 2), Down),
            follow_traces(&grid, (0, 0), Right, (5, 5))
        );

        let input = r#"F-7F7
L-JLJ"#;
        let grid = Grid::from_ascii_str(input);

        assert_eq!(HitStart, follow_traces(&grid, (0, 1), Right, (0, 3)));
        assert_eq!(HitStop, follow_traces(&grid, (0, 0), Down, (0, 2)));
    }

    #[test]
    fn test_repair_trace() {
        let input = r#"F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ"#;

        let solution = r#"F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ"#;

        let mut grid = Grid::from_ascii_str(input);
        repair_traces(&mut grid);

        assert_eq!(solution, &grid.from_ascii_to_string());
    }

    #[test]
    fn test_large_repair_trace() {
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

        let solution = r#"F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J"#;

        let mut grid = Grid::from_ascii_str(input);
        repair_traces(&mut grid);

        assert_eq!(solution, &grid.from_ascii_to_string());
    }

    #[test]
    fn test_solve_part2() {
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

        assert_eq!(2663193, solve_part2(input));
    }
}
