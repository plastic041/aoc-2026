#![allow(unused)]

use std::{collections::HashMap, hash::Hash};

use itertools::Itertools;

advent_of_code::solution!(2);

#[derive(Eq, PartialEq, Hash, Clone, Copy, Debug)]
enum COLORS {
    R,
    O,
    Y,
    G,
    B,
    V,
}

fn make_color_distance_map() -> HashMap<COLORS, HashMap<COLORS, u32>> {
    let map = HashMap::from([
        (COLORS::R, 0),
        (COLORS::O, 1),
        (COLORS::Y, 2),
        (COLORS::G, 3),
        (COLORS::B, 4),
        (COLORS::V, 5),
    ]);

    let mut color_distance = HashMap::new();
    for c_from in [
        COLORS::R,
        COLORS::O,
        COLORS::Y,
        COLORS::G,
        COLORS::B,
        COLORS::V,
    ] {
        let mut distance = HashMap::new();
        for c_to in [
            COLORS::R,
            COLORS::O,
            COLORS::Y,
            COLORS::G,
            COLORS::B,
            COLORS::V,
        ] {
            let diff: u32 = map.get(&c_to).unwrap() + 6 - map.get(&c_from).unwrap();
            let dist: u32 = diff.rem_euclid(6);
            distance.insert(c_to, if dist == 0 { 6 } else { dist });
        }
        color_distance.insert(c_from, distance);
    }

    color_distance
}

impl COLORS {
    fn new(c: char) -> Self {
        match c {
            'r' => COLORS::R,
            'o' => COLORS::O,
            'y' => COLORS::Y,
            'g' => COLORS::G,
            'b' => COLORS::B,
            'v' => COLORS::V,
            _ => panic!("unknown color"),
        }
    }
}

pub fn part_one(input: &str) -> Option<u32> {
    let colors = input.chars().map(|char| COLORS::new(char)).collect_vec();

    let map = make_color_distance_map();

    let mut distance_moved = 0;
    let mut current_color = COLORS::R;

    for color in colors {
        let dist = map.get(&current_color).and_then(|m| m.get(&color)).unwrap();
        distance_moved += dist;
        current_color = color;
    }

    Some(distance_moved)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one("obbvb");
        assert_eq!(result, Some(16));
        let result = part_one("roygbv");
        assert_eq!(result, Some(11));
        let result = part_one("vbgyor");
        assert_eq!(result, Some(30));
        let result = part_one("vvvvvv");
        assert_eq!(result, Some(35));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
