use itertools::Itertools;
use winnow::{
    Parser, Result,
    ascii::{alpha1, dec_uint},
    combinator::seq,
};

advent_of_code::solution!(8);

#[derive(PartialEq, Debug)]
struct Situation {
    seed: String,
    start: usize,
    length: usize,
}

impl Situation {
    fn parse(input: &mut &str) -> Result<Self> {
        let (seed, start, length) = seq!(
            _: "Seed: ",
            alpha1,
            _: "\nPassword start: ",
            dec_uint,
            _: "\nPassword length: ",
            dec_uint
        )
        .parse_next(input)?;

        Ok(Self {
            seed: seed.to_string(),
            length,
            start,
        })
    }
}

pub fn part_one(input: &str) -> Option<String> {
    let situation = Situation::parse.parse(input).unwrap();

    let mut letters: Vec<char> = Vec::with_capacity(situation.start * 2);

    letters.append(&mut situation.seed.chars().collect_vec());

    let mut index = 0;

    while letters.len() < situation.start + situation.length {
        let mut sub = letters[index..=index * 2]
            .iter()
            .map(|c| *c)
            .rev()
            .collect_vec();
        letters.append(&mut sub);
        index += 1;
    }

    let result = &letters[situation.start - 1..situation.start + situation.length - 1]
        .iter()
        .join("");

    Some(result.to_string())
}

pub fn part_two(_input: &str) -> Option<String> {
    None
    // let situation = Situation::parse.parse(input).unwrap();
    // let large = 100000000000000;
    // let start = situation.start + large;

    // let mut letters: Vec<char> = Vec::new();

    // letters.append(&mut situation.seed.chars().collect_vec());

    // let mut index = 0;

    // while letters.len() + index < start + situation.length {
    //     let mut sub = letters[0..=index].iter().map(|c| *c).rev().collect_vec();
    //     letters.append(&mut sub);
    //     index += 1;

    //     letters = letters[1..].iter().map(|c| *c).collect_vec();
    // }

    // let result = &letters[0..situation.length].iter().join("");

    // Some(result.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse() {
        let parsed = Situation::parse
            .parse(
                "Seed: abcde
Password start: 60
Password length: 8",
            )
            .unwrap();

        assert_eq!(
            parsed,
            Situation {
                seed: "abcde".to_string(),
                start: 60,
                length: 8
            }
        )
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
