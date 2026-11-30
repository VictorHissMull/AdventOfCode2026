use crate::solution;

static INPUT: &'static str = include_str!("input.txt");

pub struct Day00 {}

impl solution::Solution for Day00 {
    fn get_solution(&self, part_two: bool) -> Result<Box<str>, Box<dyn std::error::Error>> {
        Ok(INPUT.into())
    }
}
