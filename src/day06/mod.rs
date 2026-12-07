use std::collections::{HashMap, HashSet};

use itertools::iproduct;

use crate::solution;
use crate::tracing::prelude::*;

static INPUT: &str = include_str!("input.txt");

pub struct Day {}

impl solution::Solution for Day {
    fn get_solution(&self, partone: bool) -> Result<Option<Box<str>>, Box<dyn std::error::Error>> {
        if partone {
            Ok(Some(solve(INPUT).to_string().into_boxed_str()))
        } else {
            let coords = solve_part2(INPUT, (47, 30), (29, 59), 2026);
            Ok(Some(format!("{},{}", coords.0, coords.1).into_boxed_str()))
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

fn solve_part2(input: &str, coord1: (i64, i64), coord2: (i64, i64), target: u64) -> (i64, i64) {
    let map = parse(input);
    let side = get_side_length(&map);

    let corners: Vec<u64> = map
        .iter()
        .filter_map(|(n, k)| if k.len() == 2 { Some(*n) } else { None })
        .collect();

    let corner1 = corners[0];
    let field1 = make_distants_field(&map, corner1);
    let corner2 = corners
        .iter()
        .skip(1)
        .find(|c| *field1.get(c).unwrap() == side - 1)
        .unwrap();
    let field2 = make_distants_field(&map, *corner2);

    let (x1, y1) = triangulate_wrt_botleft_and_botright(
        side,
        *field1.get(&1).unwrap(),
        *field2.get(&1).unwrap(),
    );

    let (x2, y2) = triangulate_wrt_botleft_and_botright(
        side,
        *field1.get(&2).unwrap(),
        *field2.get(&2).unwrap(),
    );

    let delta = (x2 - x1, y2 - y1);

    let goal_delta = (coord2.0 - coord1.0, coord2.1 - coord1.1);

    let mut orientation = (-1i8, false);
    for (rot, flip) in iproduct!(0..=3i8, [false, true]) {
        let transformed = apply_orientation(delta, (rot, flip));
        if transformed == goal_delta {
            orientation = (rot, flip);
        }
    }
    if orientation.0 == -1 {
        panic!("No orientation found");
    }

    let ptarget = triangulate_wrt_botleft_and_botright(
        side,
        *field1.get(&target).unwrap(),
        *field2.get(&target).unwrap(),
    );
    let delta_1_to_target = (ptarget.0 - x1, ptarget.1 - y1);

    let transformed_delta_1_to_target = apply_orientation(delta_1_to_target, orientation);
    (
        coord1.0 + transformed_delta_1_to_target.0,
        coord1.1 + transformed_delta_1_to_target.1,
    )
}

fn get_side_length(map: &NeighboursMap) -> usize {
    map.len().isqrt()
}

fn make_distants_field(map: &NeighboursMap, light: u64) -> HashMap<u64, usize> {
    let mut distance = 0usize;
    let mut distances = HashMap::<u64, usize>::new();
    distances.insert(light, distance);

    let mut boundary = map.get(&light).unwrap().clone();
    distance += 1;
    for n in &boundary {
        distances.insert(*n, distance);
    }

    loop {
        let new_boundary: HashSet<u64> = boundary
            .iter()
            .flat_map(|n| map.get(n).unwrap())
            .filter(|n| !distances.contains_key(n))
            .copied()
            .collect();

        if new_boundary.is_empty() {
            break distances;
        }

        distance += 1;
        for &n in &new_boundary {
            distances.insert(n, distance);
        }

        boundary = new_boundary;
    }
}

fn triangulate_wrt_botleft_and_botright(side: usize, d1: usize, d2: usize) -> (i64, i64) {
    (
        ((d1 + side - 1 - d2) / 2) as i64,
        ((d1 + 1 + d2 - side) / 2) as i64,
    )
}

#[trace]
fn rotate_90(p: (i64, i64)) -> (i64, i64) {
    (p.1, -p.0)
}

fn flip_vert(p: (i64, i64)) -> (i64, i64) {
    (-p.0, p.1)
}

fn apply_orientation(mut p: (i64, i64), orientation: (i8, bool)) -> (i64, i64) {
    if orientation.1 {
        p = flip_vert(p);
    }

    for _ in 1..=orientation.0 {
        p = rotate_90(p);
    }
    p
}

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLE: &str = include_str!("example.txt");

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
    #[test]
    fn test_triangulate_wrt_botleft_and_botright() {
        fn assert_for_side_all_points(side: usize) {
            for (x, y) in iproduct!(0..side - 1, 0..side - 1) {
                let dist1 = x + y;
                let dist2 = side - 1 - x + y;
                assert_eq!(
                    (x as i64, y as i64),
                    triangulate_wrt_botleft_and_botright(side, dist1, dist2)
                );
            }
        }

        for side in (3..=42).step_by(2) {
            assert_for_side_all_points(side);
        }
    }

    #[test]
    fn test_solve_part2() {
        assert_eq!((11, 21), solve_part2(EXAMPLE, (11, 20), (10, 22), 6));
        assert_eq!((12, 22), solve_part2(EXAMPLE, (11, 20), (10, 22), 7));
    }
}
