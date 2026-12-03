use crate::solution;

static INPUT: &'static str = include_str!("input.txt");

pub struct Day {}

impl solution::Solution for Day {
    fn get_solution(&self, partone: bool) -> Result<Option<Box<str>>, Box<dyn std::error::Error>> {
        if partone {
            Ok(Some(solve(INPUT)?))
        } else {
            Ok(Some(solve_part2(INPUT)?))
        }
    }
}

fn solve(input: &str) -> Result<Box<str>, Box<dyn std::error::Error>> {
    let grid = to_tree_grid(input);
    let largest_sidelength = {
        let (h, w) = (grid.len(), grid[0].len());
        h.min(w)
    };

    let count: u64 = (2..=largest_sidelength)
        .map(|l| count_squares_of_sidelength(&grid, l))
        .sum();
    Ok(count.to_string().into_boxed_str())
}

fn to_tree_grid(input: &str) -> Box<[Box<[bool]>]> {
    input
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '#' => true,
                    '.' => false,
                    c => panic!("Unexpected char {c}"),
                })
                .collect::<Box<[bool]>>()
        })
        .collect()
}

fn count_squares_of_sidelength(grid: &[Box<[bool]>], sidelength: usize) -> u64 {
    let (h, w) = (grid.len(), grid[0].len());
    if sidelength > h.min(w) {
        panic!("sidelength {sidelength} larger than height {h} or width {w}");
    }

    let topleft = (h - sidelength, w - sidelength);

    let mut count = 0;
    for i in 0..=topleft.0 {
        for j in 0..=topleft.1 {
            if grid[i][j]
                && grid[i + sidelength - 1][j]
                && grid[i][j + sidelength - 1]
                && grid[i + sidelength - 1][j + sidelength - 1]
            {
                count += 1;
            }
        }
    }
    count
}

fn solve_part2(input: &str) -> Result<Box<str>, Box<dyn std::error::Error>> {
    let grid = to_tree_grid(input);
    let (h, w) = (grid.len(), grid[0].len());
    let smallest_gridsidelength = h.min(w);

    let mut total = 0;
    for si in 0..(smallest_gridsidelength - 1) {
        for sj in 1..(smallest_gridsidelength - si) {
            total += count_square_with_sidevector(&grid, (si, sj));
        }
    }

    Ok(total.to_string().into_boxed_str())
}

fn count_square_with_sidevector(grid: &[Box<[bool]>], sidevector: (usize, usize)) -> u64 {
    let (h, w) = (grid.len(), grid[0].len());
    let (si, sj) = sidevector;
    let length = si + sj;
    if length > h.min(w) {
        panic!("sidevector {sidevector:?} larger than what height {h} and width {w} permit");
    }

    let mut count = 0;
    for i in 0..(h - length) {
        for j in si..(w - sj) {
            if grid[i][j]
                && grid[i + si][j + sj]
                && grid[i + si + sj][j + sj - si]
                && grid[i + sj][j - si]
            {
                count += 1;
            }
        }
    }
    count
}

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLES: [(&'static str, &'static str); 5] = [
        (include_str!("example1.txt"), "1"),
        (include_str!("example2.txt"), "1"),
        (include_str!("example3.txt"), "1"),
        (include_str!("example9.txt"), "5"),
        (include_str!("example10.txt"), "30"),
    ];

    static EXAMPLES_PART2: [(&'static str, &'static str); 5] = [
        (include_str!("example11.txt"), "1"),
        (include_str!("example14.txt"), "1"),
        (include_str!("example16.txt"), "6"),
        (include_str!("example17.txt"), "5"),
        (include_str!("example18.txt"), "196"),
    ];

    #[test]
    fn test_solve() {
        for (input, ans) in EXAMPLES {
            assert_eq!(ans, solve(input).unwrap().as_ref());
        }
    }

    #[test]
    fn test_solve_part2() {
        for (input, ans) in EXAMPLES_PART2 {
            assert_eq!(ans, solve_part2(input).unwrap().as_ref());
        }
    }
}
