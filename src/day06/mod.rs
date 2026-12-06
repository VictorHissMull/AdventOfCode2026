use std::{
    collections::{HashMap, HashSet},
    mem::swap,
};

use itertools::Iterate;

use crate::solution;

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

fn solve(input: &str) -> u64 {
    let map = parse(input);
    let mut diagonal = Vec::<u64>::new();

    let corner = find_a_corner(&map);
    diagonal.push(corner);

    let mut prev = corner;
    let mut cur = {
        let n = get_neighbours_iter(&map, corner).next().unwrap();
        get_neighbours_iter(&map, n)
            .find(|n| map.get(n).unwrap().len() == 4)
            .unwrap()
    };

    diagonal.push(cur);

    while map.get(&cur).unwrap().len() != 2 {
        let next = find_next_light_on_diagonal(&map, cur, prev);
        prev = cur;
        cur = next;
        diagonal.push(cur);

        println!("{diagonal:?}")
    }

    let middle = diagonal.len() / 2;
    diagonal[middle]
}

type NeighboursMap = HashMap<u64, HashSet<u64>>;

fn find_a_corner(map: &NeighboursMap) -> u64 {
    for (key, values) in map {
        if values.len() == 2 {
            return *key;
        }
    }
    panic!("No corners???");
}

fn find_next_light_on_diagonal(map: &NeighboursMap, cur: u64, prev: u64) -> u64 {
    let prev_neighbours = map.get(&prev).unwrap();
    let sets: Vec<_> = map
        .get(&cur)
        .unwrap()
        .iter()
        .filter(|n| !prev_neighbours.contains(*n))
        .map(|n| map.get(n).unwrap())
        .collect();

    *sets[0]
        .iter()
        .find(|n| **n != cur && sets[1].contains(*n))
        .unwrap()
}

fn neighbour_count(map: &NeighboursMap, light: u64) -> usize {
    map.get(&light).unwrap().len()
}

fn get_neighbours_iter(map: &NeighboursMap, light: u64) -> impl Iterator<Item = u64> {
    map.get(&light).unwrap().iter().copied()
}

fn parse(input: &str) -> NeighboursMap {
    let mut map = NeighboursMap::new();
    for line in input.lines() {
        let (s1, s2) = line.split_once('-').unwrap();
        let from: u64 = s1.parse().unwrap();
        let tos: HashSet<u64> = s2.split(',').map(|s| s.parse::<u64>().unwrap()).collect();
        map.entry(from).or_default().extend(tos.iter());
        for to in tos {
            map.entry(to).or_default().insert(from);
        }
    }
    map
}

// fn solve_part2(input: &str) -> Result<Box<str>, Box<dyn std::error::Error>> {
//     Ok(INPUT.into())
// }

#[cfg(test)]
mod test {
    use std::env::consts::EXE_EXTENSION;

    use super::*;

    static EXAMPLE: &'static str = include_str!("example.txt");

    #[test]
    fn test_parse() {
        let mut expected = NeighboursMap::new();
        expected.insert(4, HashSet::from([1u64, 9]));
        expected.insert(9, HashSet::from([2, 4, 6]));
        expected.insert(2, HashSet::from([5, 9]));
        expected.insert(1, HashSet::from([3, 4, 6]));
        expected.insert(6, HashSet::from([1, 5, 8, 9]));
        expected.insert(5, HashSet::from([2, 6, 7]));
        expected.insert(3, HashSet::from([1, 8]));
        expected.insert(8, HashSet::from([3, 6, 7]));
        expected.insert(7, HashSet::from([5, 8]));

        let result = parse(EXAMPLE);
        for (key, values) in expected.iter() {
            assert_eq!(values, result.get(key).unwrap(), "Issue at key: {key}");
        }
        assert_eq!(expected, result);
    }

    #[test]
    fn test_find_next_light_on_diagonal() {
        let map = parse(EXAMPLE);
        assert_eq!(2, find_next_light_on_diagonal(&map, 6, 3));
    }

    #[test]
    fn test_solve() {
        assert_eq!(6, solve(EXAMPLE));
    }
}
