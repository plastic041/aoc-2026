use std::collections::HashMap;
use std::fmt::Display;

use itertools::Itertools;
use winnow::ascii::{alpha0, dec_int};
use winnow::combinator::{alt, separated_pair, seq};
use winnow::{ModalResult, Parser};

advent_of_code::solution!(7);

#[derive(PartialEq, Debug, Clone)]
enum InstructionType {
    At(i32, i32),
    Away(i32, i32, String),
    Between(String, String),
}

#[derive(PartialEq, Debug, Clone)]
struct Instruction {
    id: String,
    instruction_type: InstructionType,
}

impl Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.instruction_type {
            InstructionType::At(x, y) => write!(f, "{} is at {}, {}", self.id, x, y),
            InstructionType::Away(x, y, ref from_id) => {
                write!(f, "{} is {}, {} from {}", self.id, x, y, from_id)
            }
            InstructionType::Between(ref a, ref b) => {
                write!(f, "{} is between {} and {}", self.id, a, b)
            }
        }
    }
}

/// A is between X and Y
fn parse_instruction_between(input: &mut &str) -> ModalResult<Instruction> {
    let (id, from_id_1, from_id_2): (&str, &str, &str) =
        seq!(alpha0, _: " is between ", alpha0, _: " and ", alpha0).parse_next(input)?;

    Ok(Instruction {
        id: id.to_string(),
        instruction_type: InstructionType::Between(from_id_1.to_string(), from_id_2.to_string()),
    })
}

/// A is -123,+123 from B
fn parse_instruction_away(input: &mut &str) -> ModalResult<Instruction> {
    let (id, (x, y), away_id): (&str, (i32, i32), &str) =
        seq!(alpha0, _: " is ", parse_pair, _: " from ", alpha0).parse_next(input)?;

    Ok(Instruction {
        id: id.to_string(),
        instruction_type: InstructionType::Away(x, y, away_id.to_string()),
    })
}

fn parse_number(input: &mut &str) -> ModalResult<i32> {
    alt(("+0".map(|_| 0), "-0".map(|_| 0), dec_int)).parse_next(input)
}

fn parse_pair(input: &mut &str) -> ModalResult<(i32, i32)> {
    separated_pair(parse_number, ",", parse_number).parse_next(input)
}

/// A is at 10606,13707
fn parse_instruction_at(input: &mut &str) -> ModalResult<Instruction> {
    let (id, (x, y)): (&str, (i32, i32)) =
        seq!(alpha0, _: " is at ", parse_pair).parse_next(input)?;

    Ok(Instruction {
        id: id.to_string(),
        instruction_type: InstructionType::At(x, y),
    })
}

fn parse_instruction(input: &mut &str) -> ModalResult<Instruction> {
    alt((
        parse_instruction_at,
        parse_instruction_away,
        parse_instruction_between,
    ))
    .parse_next(input)
}

fn get_coord(
    cache: &HashMap<String, (i32, i32)>,
    instruction_map: &HashMap<String, Instruction>,
    id: String,
) -> Option<(i32, i32)> {
    let instruction = instruction_map.get(&id)?;
    match instruction.instruction_type {
        InstructionType::At(x, y) => Some((x, y)),
        InstructionType::Away(x, y, ref from_id) => {
            let (dx, dy) = get_coord(cache, instruction_map, from_id.to_string())?;
            return Some((x + dx, y + dy));
        }
        InstructionType::Between(ref a, ref b) => {
            let (a1, b1) = get_coord(cache, instruction_map, a.to_string())?;
            let (a2, b2) = get_coord(cache, instruction_map, b.to_string())?;
            return Some(((a1 + a2) / 2, (b1 + b2) / 2));
        }
    }
}

pub fn part_one(input: &str) -> Option<String> {
    let instructions = input
        .lines()
        .map(|mut line: &str| parse_instruction.parse_next(&mut line).unwrap())
        .collect_vec();

    let mut cache: HashMap<String, (i32, i32)> = HashMap::new();
    let mut instruction_map: HashMap<String, Instruction> = HashMap::new();

    for instruction in instructions {
        let cloned = instruction.clone();
        if let InstructionType::At(x, y) = instruction.instruction_type {
            cache.insert(cloned.id, (x, y));
        }
        instruction_map.insert(instruction.id.clone(), instruction);
    }

    let coord = get_coord(&cache, &instruction_map, "SHOVEL".to_string()).unwrap();

    Some(format!("{},{}", coord.0, coord.1))
}

pub fn part_two(input: &str) -> Option<String> {
    let instructions = input
        .lines()
        .map(|mut line: &str| parse_instruction.parse_next(&mut line).unwrap())
        .collect_vec();

    let mut cache: HashMap<String, (i32, i32)> = HashMap::new();
    let mut instruction_map: HashMap<String, Instruction> = HashMap::new();

    for instruction in &instructions {
        if let InstructionType::At(x, y) = instruction.instruction_type {
            cache.insert(instruction.id.clone(), (x, y));
        }
        instruction_map.insert(instruction.id.clone(), instruction.clone());
    }

    for instruction in instructions {
        let id = instruction.id;
        let result = try_find(&cache, &instruction_map, id.clone());

        if let Some((x, y)) = result {
            println!("#{id}: {x},{y}");
        }
    }

    None
}

fn try_find(
    cache: &HashMap<String, (i32, i32)>,
    instruction_map: &HashMap<String, Instruction>,
    id: String,
) -> Option<(i32, i32)> {
    let cache = cache.clone();
    let instruction_map = instruction_map.clone();

    get_coord(&cache, &instruction_map, id)
}

#[cfg(test)]
mod tests {
    use winnow::{
        combinator::{opt, preceded},
        error::ContextError,
        token::literal,
    };

    use super::*;

    #[test]
    fn test_parse_0() {
        let a = parse_pair.parse_next(&mut "+0,-0").unwrap();
        assert_eq!(a, (0, 0));
    }

    #[test]
    fn test_r() {
        assert!(
            preceded(opt("a"), literal::<&str, &str, ContextError>("00"))
                .parse("a00")
                .is_ok()
        );

        assert!(
            preceded(opt("a"), literal::<&str, &str, ContextError>("00"))
                .parse("00")
                .is_ok()
        );
    }

    #[test]
    fn test_parse_instruction() {
        let at = parse_instruction(&mut "A is at 10606,13707").unwrap();
        assert_eq!(
            at,
            Instruction {
                id: "A".to_string(),
                instruction_type: InstructionType::At(10606, 13707)
            }
        );
        let away = parse_instruction(&mut "B is +17,-161 from A").unwrap();
        assert_eq!(
            away,
            Instruction {
                id: "B".to_string(),
                instruction_type: InstructionType::Away(17, -161, "A".to_string())
            }
        );
        let between = parse_instruction(&mut "SHOVEL is between F and C").unwrap();
        assert_eq!(
            between,
            Instruction {
                id: "SHOVEL".to_string(),
                instruction_type: InstructionType::Between("F".to_string(), "C".to_string())
            }
        );
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("10185,13797".to_string()));
    }
}
