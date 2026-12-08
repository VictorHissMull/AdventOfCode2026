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
            // Ok(Some(solve_part2(INPUT)?))

            Ok(None)
        }
    }
}

fn solve(input: &str) -> Result<Box<str>, Box<dyn std::error::Error>> {
    let instructions = parse(input);
    let mut stack = InstrStack::new();

    let shovelinstr = instructions.get_key_value("SHOVEL").unwrap();
    stack.push(shovelinstr);

    let coordinatesmap = resolve(&instructions, stack);
    let shovel_coord = coordinatesmap.get("SHOVEL").unwrap();

    Ok(format!("{},{}", shovel_coord.x, shovel_coord.y).into())
}

// fn solve_part2(input: &str) -> Result<Box<str>, Box<dyn std::error::Error>> {
//     let instructions = parse(input);
//     let mut stack = InstrStack::new();
//
//     let shovelinstr = instructions.get_key_value("X").unwrap();
//     stack.push(shovelinstr);
//
//     let coordinatesmap = resolve(&instructions, stack);
//     let shovel_coord = coordinatesmap.get("X").unwrap();
//
//     Ok(format!("{},{}", shovel_coord.x, shovel_coord.y).into())
// }

fn resolve<'a>(instructions: &'a InstrMap, mut stack: InstrStack<'a>) -> CoordMap {
    let mut coords = CoordMap::new();

    while let Some((key, instr)) = stack.pop() {
        if coords.contains_key(key) {
            continue;
        }

        match instr {
            Instr::At(coord) => {
                coords.insert(key.clone(), *coord);
            }
            Instr::From { delta, from } => {
                if let Some(&from_coord) = coords.get(from) {
                    let coord = Coord {
                        x: from_coord.x + delta.x,
                        y: from_coord.y + delta.y,
                    };
                    coords.insert(key.clone(), coord);
                } else {
                    stack.push((key, instr));
                    let instr = instructions.get(from).unwrap();
                    stack.push((from, instr));
                }
            }
            Instr::Between { left, right } => match (coords.get(left), coords.get(right)) {
                (_, None) => {
                    stack.push((key, instr));
                    let instr = instructions.get(right).unwrap();
                    stack.push((right, instr));
                }
                (None, _) => {
                    stack.push((key, instr));
                    let instr = instructions.get(left).unwrap();
                    stack.push((left, instr));
                }
                (Some(coordl), Some(coordr)) => {
                    let mid = Coord {
                        x: (coordr.x + coordl.x) / 2,
                        y: (coordr.y + coordl.y) / 2,
                    };
                    coords.insert(key.clone(), mid);
                }
            },
        }
    }

    coords
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Coord {
    x: i64,
    y: i64,
}

type Name = String;
type CoordMap = HashMap<Name, Coord>;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Instr {
    At(Coord),
    From { delta: Coord, from: Name },
    Between { left: Name, right: Name },
}

type InstrMap = HashMap<Name, Instr>;
type InstrStack<'a> = Vec<(&'a Name, &'a Instr)>;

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

fn parse(input: &str) -> InstrMap {
    input.lines().map(Instr::from_str).collect()
}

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

    #[test]
    fn test_solve() {
        assert_eq!(EXAMPLE_ANSWER.trim(), solve(EXAMPLE).unwrap().as_ref());
    }
}
