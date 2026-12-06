use std::{collections::HashMap, mem::swap};

use crate::solution;

static INPUT: &'static str = include_str!("input.txt");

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
    let corner = find_a_corner(&map);
    let side = determine_sidelength(&map, corner);
    let halfside = side / 2;

    let mut cur = {
        let n_sets: Vec<_> = map
            .get(&corner)
            .unwrap()
            .iter()
            .map(|n| map.get(n).unwrap())
            .collect();
        *n_sets[0]
            .iter()
            .find(|n| *n != &corner && n_sets[1].contains(*n))
            .unwrap()
    };
    let mut prev = corner;

    println!("halfside: {halfside}");

    for _ in 2..=halfside {
        println!("prev: {prev} curr: {cur}");

        let tmp = cur;
        cur = find_next_light_on_diagonal(&map, cur, prev);
        prev = tmp;
    }
    cur
}

type NeighboursMap = HashMap<u64, Vec<u64>>;

fn find_a_corner(map: &NeighboursMap) -> u64 {
    for (key, values) in map {
        if values.len() == 2 {
            return *key;
        }
    }
    panic!("No corner???");
}

fn determine_sidelength(map: &NeighboursMap, corner: u64) -> u64 {
    let mut cur = corner;
    let mut next = *list_neighbours_on_a_side(map, corner).first().unwrap();
    let mut length = 2u64;
    loop {
        length += 1;
        let neighbours = list_neighbours_on_a_side(map, next);
        if neighbours.len() == 2 {
            return length;
        }

        cur = *neighbours
            .iter()
            .find(|candidate| *candidate != &cur)
            .unwrap();

        swap(&mut next, &mut cur);
    }
}

fn list_neighbours_on_a_side(map: &NeighboursMap, light: u64) -> Vec<u64> {
    map.get(&light)
        .unwrap()
        .iter()
        .filter(|candidate| map.get(candidate).unwrap().len() < 4)
        .copied()
        .collect()
}

fn find_other_neighbour_on_a_side(
    map: &NeighboursMap,
    light_on_a_side: u64,
    neighbour_on_one_side: u64,
) -> u64 {
    list_neighbours_on_a_side(map, light_on_a_side)
        .into_iter()
        .find(|candidate| *candidate != neighbour_on_one_side)
        .unwrap()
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

fn parse(input: &str) -> NeighboursMap {
    let mut map = NeighboursMap::new();
    for line in input.lines() {
        let (s1, s2) = line.split_once('-').unwrap();
        let from: u64 = s1.parse().unwrap();
        let tos: Vec<u64> = s2.split(',').map(|s| s.parse::<u64>().unwrap()).collect();

        {
            let found_tos = map.entry(from).or_insert(Vec::with_capacity(3));
            for to in &tos {
                if !found_tos.contains(to) {
                    found_tos.push(*to);
                }
            }
        }
        for to in &tos {
            let tos_tos = map.entry(*to).or_insert(Vec::with_capacity(3));
            if !tos_tos.contains(&from) {
                tos_tos.push(from);
            }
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
        expected.insert(4, vec![1, 9]);
        expected.insert(9, vec![2, 4, 6]);
        expected.insert(2, vec![5, 9]);
        expected.insert(1, vec![3, 4, 6]);
        expected.insert(6, vec![1, 5, 8, 9]);
        expected.insert(5, vec![2, 6, 7]);
        expected.insert(3, vec![1, 8]);
        expected.insert(8, vec![3, 6, 7]);
        expected.insert(7, vec![5, 8]);

        let mut result = parse(EXAMPLE);
        for tos in result.values_mut() {
            tos.sort();
        }

        for (key, values) in expected.iter() {
            assert_eq!(values, result.get(key).unwrap(), "Issue at key: {key}");
        }
        assert_eq!(expected, result);
    }

    #[test]
    fn test_determine_sidelength() {
        let map = parse(EXAMPLE);
        let corner = find_a_corner(&map);
        assert_eq!(3, determine_sidelength(&map, corner));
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
