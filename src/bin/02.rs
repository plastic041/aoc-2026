#![allow(unused)]

use std::{collections::HashMap, hash::Hash};

use itertools::Itertools;

advent_of_code::solution!(2);

#[derive(Eq, PartialEq, Hash, Clone, Copy, Debug)]
enum Color {
    R,
    O,
    Y,
    G,
    B,
    V,
}

fn make_color_distance_map() -> HashMap<Color, HashMap<Color, u32>> {
    let map = HashMap::from([
        (Color::R, 0),
        (Color::O, 1),
        (Color::Y, 2),
        (Color::G, 3),
        (Color::B, 4),
        (Color::V, 5),
    ]);

    let mut color_distance = HashMap::new();
    for c_from in [Color::R, Color::O, Color::Y, Color::G, Color::B, Color::V] {
        let mut distance = HashMap::new();
        for c_to in [Color::R, Color::O, Color::Y, Color::G, Color::B, Color::V] {
            let diff: u32 = map.get(&c_to).unwrap() + 6 - map.get(&c_from).unwrap();
            let dist: u32 = diff.rem_euclid(6);
            distance.insert(c_to, if dist == 0 { 6 } else { dist });
        }
        color_distance.insert(c_from, distance);
    }

    color_distance
}

impl Color {
    fn new(c: char) -> Self {
        match c {
            'r' => Color::R,
            'o' => Color::O,
            'y' => Color::Y,
            'g' => Color::G,
            'b' => Color::B,
            'v' => Color::V,
            _ => panic!("unknown color"),
        }
    }
}

pub fn part_one(input: &str) -> Option<u32> {
    let colors = input.chars().map(|char| Color::new(char)).collect_vec();

    let map = make_color_distance_map();

    let mut distance_moved = 0;
    let mut current_color = Color::R;

    for color in colors {
        let dist = map.get(&current_color).and_then(|m| m.get(&color)).unwrap();
        distance_moved += dist;
        current_color = color;
    }

    Some(distance_moved)
}

pub fn part_two(input: &str) -> Option<u32> {
    let mut colors = input.chars().map(|char| Color::new(char)).collect_vec();
    let map = HashMap::from([
        (Color::R, 0),
        (Color::V, 1),
        (Color::B, 2),
        (Color::G, 3),
        (Color::Y, 4),
        (Color::O, 5),
    ]);

    colors.sort_by(|a, b| map.get(a).unwrap().cmp(map.get(b).unwrap()));

    let map = make_color_distance_map();

    let mut distance_moved = 0;
    let mut current_color = Color::R;

    for color in colors {
        let dist = map.get(&current_color).and_then(|m| m.get(&color)).unwrap();
        distance_moved += dist;
        current_color = color;
    }

    Some(distance_moved)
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
        let result = part_two("rybryb");
        assert_eq!(result, Some(32));
        let result = part_two("vrvbvg");
        assert_eq!(result, Some(33));
        let result = part_two("groovyyoyo");
        assert_eq!(result, Some(55));
        let result = part_two("roygbvroygbvroygbv");
        assert_eq!(result, Some(103));
    }
}
