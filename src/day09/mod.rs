use crate::{
    day09::FollowResult::{FoundDmgTrace, HitStart},
    solution,
};
use core::fmt;
use itertools::{Either, Itertools, iproduct};
use std::fmt::Write;
use std::{collections::HashSet, fmt::Display};

use trace_macro::trace;
use tracing::{debug, info};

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
    while !put_in_traces_single_scan(&mut grid).is_some_and(|traces| traces.is_empty()) {}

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

#[derive(Debug, Clone, PartialEq, Eq)]
struct Choice {
    pos: Pos,
    dir: Direction,
    trace: u8,
    deduced_positions: Vec<Pos>,
}

impl Choice {
    fn new(p: Pos, d: Direction, ch: u8) -> Self {
        Self {
            pos: p,
            dir: d,
            trace: ch,
            deduced_positions: Vec::new(),
        }
    }
}

impl Display for Choice {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "({:?}, {:?}, {}, {:?})",
            self.pos,
            self.dir,
            char::from(self.trace),
            self.deduced_positions
        )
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

/// Return None if grid is inconsistent
fn put_in_traces_single_scan(grid: &mut Grid) -> Option<Vec<((usize, usize), u8)>> {
    let mut traces = Vec::new();
    for (i, j) in iproduct!(0..grid.height(), 0..grid.width()) {
        if grid[i][j] != b'.' {
            continue;
        }

        let mut connections = possible_connecting_directions(grid, (i, j));

        match connections.len() {
            0 | 1 => return None,
            2 => {
                let (d1, _) = connections[0];
                let (d2, _) = connections[1];
                let ch = char_from_two_dirs([d1, d2]);
                traces.push(((i, j), ch));
            }
            _ => {
                connections.retain(|(_, ch)| *ch != b'.');
                if connections.len() == 2 {
                    let (d1, _) = connections[0];
                    let (d2, _) = connections[1];
                    let ch = char_from_two_dirs([d1, d2]);
                    traces.push(((i, j), ch));
                }
            }
        }
    }

    for ((i, j), ch) in traces.iter().copied() {
        *grid.get_mut_unchecked((i, j)) = ch;
    }

    Some(traces)
}

fn repair_traces(grid: &mut Grid) {
    // part 1 pass
    while !put_in_traces_single_scan(grid).is_some_and(|traces| traces.is_empty()) {}

    let loop_len = grid.iter().filter(|&&ch| ch != b'#').count();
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
    if let FoundDmgTrace(p, d) = follow_traces(grid, start, d) {
        determine_choices(grid, p, d.opposite(), &mut stack);
    } else {
        panic!("Already solved???");
    }

    let mut step = 0u128;
    'choices: while let Some(choice) = stack.last_mut() {
        step += 1;
        if step.is_multiple_of(10_000) {
            info!("{}", dmg_traces_count);
            info!("grid at step {:<4}:\n{}", step, grid.from_ascii_to_string());
        }

        let &mut Choice {
            pos: p,
            dir: d,
            trace: ch,
            ..
        } = choice;

        *grid.get_mut_unchecked(p) = ch;
        dmg_traces_count -= 1;

        // Part 1 pass with bookkeeping
        loop {
            if let Some(traces) = put_in_traces_single_scan(grid) {
                if traces.is_empty() {
                    break;
                }
                dmg_traces_count -= traces.len();
                choice
                    .deduced_positions
                    .extend(traces.into_iter().map(|(p, _)| p));
            } else {
                // Choice introduced inconsistency
                dmg_traces_count += pop_choice_and_reset_grid(grid, &mut stack);
                continue 'choices;
            }
        }

        debug!("traces left: {dmg_traces_count}");
        // debug!("stack:       [{}]", stack.iter().join(", "));
        // debug!("grid:\n{}", grid.from_ascii_to_string());

        let stack_points: Vec<_> = stack
            .iter()
            .map(|Choice { pos, .. }| pos)
            .copied()
            .collect();
        println!("grid:\n{}", to_string_with_highlight(grid, &stack_points));

        match follow_traces(grid, p, d) {
            FoundDmgTrace(p, d) => {
                if 0 == determine_choices(grid, p, d.opposite(), &mut stack) {
                    // No choice so no solution
                    dmg_traces_count += pop_choice_and_reset_grid(grid, &mut stack);
                }
            }
            HitStart(count) => {
                if dmg_traces_count == 0 && count == loop_len {
                    return;
                }
                dmg_traces_count += pop_choice_and_reset_grid(grid, &mut stack);
            }
        };
    }

    panic!("No solution");
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FollowResult {
    FoundDmgTrace((usize, usize), Direction),
    HitStart(usize),
}

/// Returns a `FollowResult` variant containing the number of steps traced
/// if we hit position `stop` or `start`.
fn follow_traces(grid: &Grid, start: (usize, usize), mut direction: Direction) -> FollowResult {
    let mut cur = start;
    let mut ch;
    let mut count = 0;

    loop {
        count += 1;
        (cur, ch) = neighbour_in_dir(grid, cur, direction).unwrap();

        if ch == b'.' {
            return FoundDmgTrace(cur, direction);
        }
        if cur == start {
            return HitStart(count);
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

/// Pops traces from the stack and reset it and deduced traces on the grid.
/// Also checks for parent choice and pops and resets associated positions
/// on the grid it if applicable.
///
/// Returns the number of traces reset on the grid.
fn pop_choice_and_reset_grid(grid: &mut Grid, stack: &mut Vec<Choice>) -> usize {
    let mut pos_to_reset = Vec::new();

    let choice = stack.pop().unwrap();
    debug!("Resetting {}", choice);
    let mut p = choice.pos;
    pos_to_reset.push(p);
    pos_to_reset.extend(choice.deduced_positions);

    while stack.last().is_some_and(|top| top.pos != p) {
        let choice = stack.pop().unwrap();
        debug!("Resetting {}", choice);
        p = choice.pos;
        pos_to_reset.push(p);
        pos_to_reset.extend(choice.deduced_positions);
    }

    for &p in &pos_to_reset {
        *grid.get_mut_unchecked(p) = b'.';
    }

    pos_to_reset.len()
}

fn to_string_with_highlight(grid: &Grid, hls: &[Pos]) -> String {
    let mut output = String::with_capacity((grid.width() + 10) * grid.height());

    for i in 0..grid.height() {
        if i > 0 {
            _ = writeln!(output);
        }
        for j in 0..grid.width() {
            let c = grid[i][j] as char;
            if hls.contains(&(i, j)) {
                const ESC: char = 0o33 as char;
                _ = write!(output, "{ESC}[43m{}{ESC}[0m", c);
            } else {
                _ = write!(output, "{c}");
            }
        }
    }
    output
}

fn find_next_start(grid: &Grid, prev: Pos) -> Option<(Pos, Direction, Direction)> {
    grid.iter_pos()
        .skip_while(|&(p, _)| p != prev)
        .skip(1)
        .find_map(|(p, &ch)| {
            if ch != b'#' && ch != b'.' {
                Some((p, ch))
            } else {
                None
            }
        })
        .map(|(start, ch)| {
            let dirs = connecting_directions(ch);
            (start, dirs[0], dirs[1])
        })
}

#[derive(Debug, PartialEq, Eq)]
struct Circuit {
    body: HashSet<Pos>,
    head: Pos,
    tail: Pos,
}

impl PartialOrd for Circuit {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Circuit {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match self.head.cmp(&other.head) {
            std::cmp::Ordering::Equal => self.tail.cmp(&other.tail),
            r => r,
        }
    }
}

#[trace(ret)]
fn find_all_circuits(grid: &Grid) -> Vec<Circuit> {
    let mut circuits = Vec::<Circuit>::new();

    let mut prev = (0, 0);

    'circuits: while let Some((start, forward, back)) = find_next_start(grid, prev) {
        for c in &circuits {
            if c.body.contains(&start) {
                prev = start;
                continue 'circuits;
            }
        }

        debug!("Looking for circuit with start {start:?}");

        let follow = |start, dir, body: &mut HashSet<Pos>| {
            let mut cur = start;
            let mut direction = dir;
            let mut ch;

            loop {
                body.insert(cur);
                (cur, ch) = neighbour_in_dir(grid, cur, direction).unwrap();

                if ch == b'.' || cur == start {
                    break cur;
                }

                direction = *connecting_directions(ch)
                    .iter()
                    .find(|&&d| d != direction.opposite())
                    .unwrap();
            }
        };

        let mut body = HashSet::new();
        let head = follow(start, forward, &mut body);
        if head == start {
            circuits.push(Circuit {
                body,
                head: start,
                tail: start,
            });
        } else {
            let tail = follow(start, back, &mut body);
            circuits.push(Circuit { body, head, tail });
        }
        prev = start;
    }

    circuits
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

        while !put_in_traces_single_scan(&mut grid).is_some_and(|traces| traces.is_empty()) {}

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
            follow_traces(&grid, (0, 0), Down)
        );
        assert_eq!(
            FoundDmgTrace((1, 2), Down),
            follow_traces(&grid, (0, 0), Right)
        );

        let input = r#"F-7F7
L-JLJ"#;
        let grid = Grid::from_ascii_str(input);

        assert_eq!(HitStart(6), follow_traces(&grid, (0, 1), Right));
    }

    #[test]
    fn test_find_all_circuits() {
        let input = r#"F-7F7
L-JLJ"#;
        let grid = Grid::from_ascii_str(input);
        let mut expected = vec![
            Circuit {
                body: HashSet::from([(0, 0), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2)]),
                head: (0, 1),
                tail: (0, 1),
            },
            Circuit {
                body: HashSet::from([(0, 3), (0, 4), (1, 3), (1, 4)]),
                head: (0, 3),
                tail: (0, 3),
            },
        ];

        let mut circuits = find_all_circuits(&grid);
        debug!("{circuits:?}");

        expected.sort();
        circuits.sort();
        assert_eq!(expected, circuits);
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
