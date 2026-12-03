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
    let grid = to_tree_grid(input);
    let largest_sidelength = {
        let (h, w) = (grid.len(), grid[0].len());
        h.min(w)
    };

    let count: u64 = (2..=largest_sidelength).map(|l| count_squares_of_sidelength(&grid, l)).sum();
    Ok(count.to_string().into_boxed_str())
}

fn to_tree_grid(input: &str) -> Box<[Box<[bool]>]> {
    input.lines().map(|line| line.chars().map(|c| match c {
        '#' => true,
        '.' => false,
        c => panic!("Unexpected char {c}"),
    }).collect::<Box<[bool]>>()).collect()
}

fn count_squares_of_sidelength(grid: &[Box<[bool]>], sidelength: usize) -> u64 {
    let (h, w) = (grid.len(), grid[0].len());
    if sidelength > h.min(w) {
        panic!("sidelength {sidelength} larger than height {h} or width {w}");
    }

    let topleft = (h - sidelength , w - sidelength);

    let mut count = 0;
    for i in 0..=topleft.0 {
        for j in 0..=topleft.1{
            if grid[i][j] && grid[i + sidelength - 1][j] && grid[i][j + sidelength - 1] && grid[i + sidelength - 1][j + sidelength - 1]{
                count += 1;
            }
        }
    };
    count
}

// fn solve_part2(input: &str) -> Result<Box<str>, Box<dyn std::error::Error>> {
//     Ok(INPUT.into())
// }

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLES: [(&'static str, &'static str); 5] = [
        (include_str!("example1.txt"), "1"),
        (include_str!("example2.txt"), "1"),
        (include_str!("example3.txt"), "1"),
        (include_str!("example9.txt"), "5"),
        (include_str!("example10.txt"), "30")
    ];

    #[test]
    fn test_solve() {
        for (input, ans) in EXAMPLES {
            assert_eq!(ans, solve(input).unwrap().as_ref());
        }
    }
}
