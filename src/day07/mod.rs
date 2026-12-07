use std::{collections::HashMap, rc::Rc};

use crate::solution;
use regex::regex;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Coord {
    x: i64,
    y: i64,
}

type Name = String;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Instr {
    At(Coord),
    From { delta: Coord, from: Name },
    Between { left: Name, right: Name },
}

impl Instr {
    fn from_str(s: &str) -> (Name, Self) {
        if let Some(caps) = regex!(r"^([A-Z]+) is at ([0-9]+),([0-9]+)").captures(s) {
            let key: Name = caps[1].into();
            let coord = Coord {
                x: caps[2].parse().unwrap(),
                y: caps[3].parse().unwrap(),
            };

            return (key, Instr::At(coord));
        }

        if let Some(caps) =
            regex!(r"^([A-Z]+) is ([+-][0-9]+),([+-][0-9]+) from ([A-Z]+)").captures(s)
        {
            let key: Name = caps[1].into();
            let delta = Coord {
                x: caps[2].parse().unwrap(),
                y: caps[3].parse().unwrap(),
            };
            let from: Name = caps[4].into();

            return (key, Instr::From { delta, from });
        }

        if let Some(caps) = regex!(r"^([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").captures(s) {
            let key: Name = caps[1].into();
            let left: Name = caps[2].into();
            let right: Name = caps[3].into();

            return (key, Instr::Between { left, right });
        }

        panic!("Cannot parse {s} to instruction");
    }
}

type InstrMap = HashMap<Name, Instr>;

fn parse(input: &str) -> InstrMap {
    unimplemented!()
}

// fn solve_part2(input: &str) -> Result<Box<str>, Box<dyn std::error::Error>> {
//     Ok(INPUT.into())
// }

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLE: &str = include_str!("example.txt");
    static EXAMPLE_ANSWER: &str = include_str!("example_answer.txt");

    #[test]
    fn test_instr_from_str() {
        let s = "A is at 10606,13707";
        let a = Name::from("A");

        let expected = (a.clone(), Instr::At(Coord { x: 10606, y: 13707 }));
        assert_eq!(expected, Instr::from_str(s));

        let s = "B is +17,-161 from A";
        let b = Name::from("B");

        let expected = (
            b.clone(),
            Instr::From {
                delta: Coord { x: 17, y: -161 },
                from: a.clone(),
            },
        );
        assert_eq!(expected, Instr::from_str(s));

        let s = "SHOVEL is between A and B";
        let shovel = Name::from("SHOVEL");

        let expected = (shovel, Instr::Between { left: a, right: b });

        assert_eq!(expected, Instr::from_str(s));
    }

    // #[test]
    // fn test_solve() {
    //     assert_eq!(EXAMPLE_ANSWER, solve(EXAMPLE).unwrap().as_ref());
    // }
}
