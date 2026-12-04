#![allow(unused)]

use itertools::Itertools;
use std::collections::HashSet;

advent_of_code::solution!(4);

#[derive(Eq, PartialEq, Hash, Clone, Copy, Debug)]
enum Color {
    R,
    O,
    Y,
    G,
    B,
    V,
    Any,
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
            '?' => Color::Any,
            _ => panic!("unknown color"),
        }
    }
}

struct Barcode {
    colors: Vec<Color>,
}

impl Barcode {
    fn new(input: &str) -> Self {
        Self {
            colors: input.chars().map(Color::new).collect_vec(),
        }
    }
}

fn format_colors(colors: &[Color]) -> String {
    colors
        .iter()
        .map(|c| match c {
            Color::R => 'r',
            Color::O => 'o',
            Color::Y => 'y',
            Color::G => 'g',
            Color::B => 'b',
            Color::V => 'v',
            Color::Any => '?',
        })
        .join("")
}

fn check_pass(chunks: &Vec<&[Color]>) -> bool {
    for index in 0..chunks[0].len() {
        let mut color_count = 0;

        // let colors = chunks.iter().map(|chunk| chunk[index]).collect_vec();

        // let colors = colors.iter().filter(|c| **c != Color::Any).collect_vec();

        let colors = chunks
            .iter()
            .map(|chunk| chunk[index])
            .filter(|c| *c != Color::Any)
            .collect_vec();

        let first_ = colors.first();
        if let Some(first) = first_ {
            let is_all_same = colors.iter().all(|&item| item == *first);
            if !is_all_same {
                return false;
            }
        }
    }

    true
}

fn find_length(barcode: Barcode) -> usize {
    for length in 1..barcode.colors.len() {
        let mut binding = barcode.colors.clone();
        binding.extend(
            [Color::Any]
                .repeat(length - barcode.colors.len().rem_euclid(length))
                .iter(),
        );

        let chunks = binding.chunks(length).collect_vec();
        let is_valid = check_pass(&chunks);
        if is_valid {
            return length;
        }
    }

    return barcode.colors.len();
}

pub fn part_one(input: &str) -> Option<usize> {
    let barcodes = input.lines().map(Barcode::new);

    Some(barcodes.map(|barcode| find_length(barcode)).sum())
}

pub fn part_two(input: &str) -> Option<usize> {
    let barcode = Barcode::new(&input.lines().join(""));

    Some(find_length(barcode))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pass() {
        let not_pass = check_pass(&vec![
            &vec![Color::R, Color::B],
            &vec![Color::B, Color::Any],
            &vec![Color::Any, Color::B],
        ]);
        assert!(!not_pass);

        let pass = check_pass(&vec![
            &vec![Color::R, Color::Any],
            &vec![Color::Any, Color::Any],
            &vec![Color::Any, Color::B],
        ]);
        assert!(pass);
    }

    #[test]
    fn test_barcode() {
        let barcode = Barcode::new("o??v???y");
        let length = find_length(barcode);
        assert_eq!(length, 5);
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(
            "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r",
        );
        assert_eq!(result, Some(16));
    }
}
