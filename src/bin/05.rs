advent_of_code::solution!(5);

use itertools::Itertools;
use std::collections::HashSet;
use winnow::{
    ModalResult, Parser,
    ascii::digit1,
    combinator::{alt, delimited, preceded, separated, separated_pair},
};

#[derive(PartialEq, Eq, Debug, Ord, PartialOrd, Clone, Hash, Copy)]
enum Button {
    Backspace,
    Divide(i32),
    Multiply(i32),
    Octal,
    Replace(i32, i32),
    Value(i32),
}

impl Button {
    fn apply(self, prev: i32) -> i32 {
        match self {
            Button::Value(v) => prev * 10 + v,
            Button::Multiply(v) => prev * v,
            Button::Divide(v) => prev / v,
            Button::Replace(a, b) => {
                str::parse(&prev.to_string().replace(&a.to_string(), &b.to_string())).unwrap()
            }
            Button::Octal => str::parse(&format!("{:o}", prev)).unwrap(),
            Button::Backspace => prev / 10,
        }
    }
}

fn parse_i32(input: &mut &str) -> ModalResult<i32> {
    digit1.try_map(|s| str::parse(s)).parse_next(input)
}

fn parse_backspace(input: &mut &str) -> ModalResult<Button> {
    "bksp".map(|_| Button::Backspace).parse_next(input)
}

fn parse_octal(input: &mut &str) -> ModalResult<Button> {
    "oct".map(|_| Button::Octal).parse_next(input)
}

fn parse_replace(input: &mut &str) -> ModalResult<Button> {
    let (mut a, mut b) = separated_pair(digit1, "->", digit1).parse_next(input)?;

    let an = parse_i32.parse_next(&mut a)?;
    let bn = parse_i32.parse_next(&mut b)?;

    Ok(Button::Replace(an, bn))
}

fn parse_divide(input: &mut &str) -> ModalResult<Button> {
    preceded("/", digit1)
        .try_map(|b| str::parse(b).map(|n| Button::Divide(n)))
        .parse_next(input)
}

fn parse_multiply(input: &mut &str) -> ModalResult<Button> {
    preceded("*", digit1)
        .try_map(|b| str::parse(b).map(|n| Button::Multiply(n)))
        .parse_next(input)
}

fn parse_value(input: &mut &str) -> ModalResult<Button> {
    digit1
        .try_map(|b| str::parse(b).map(|n| Button::Value(n)))
        .parse_next(input)
}

/// [something] -> Button
fn parse_button(input: &mut &str) -> ModalResult<Button> {
    delimited(
        "[",
        alt((
            parse_backspace,
            parse_octal,
            parse_replace,
            parse_multiply,
            parse_divide,
            parse_value,
        )),
        "]",
    )
    .parse_next(input)
}

fn parse_buttons(input: &mut &str) -> ModalResult<Vec<Button>> {
    separated(1.., parse_button, " ").parse_next(input)
}

pub fn part_one(input: &str) -> Option<i32> {
    let buttons = parse_buttons.parse(input).unwrap();

    let combi1 = (1..=1)
        .map(|_| buttons.clone())
        .multi_cartesian_product()
        .collect_vec();
    let combi2 = (1..=2)
        .map(|_| buttons.clone())
        .multi_cartesian_product()
        .collect_vec();
    let combi3 = (1..=3)
        .map(|_| buttons.clone())
        .multi_cartesian_product()
        .collect_vec();

    let mut set = HashSet::new();
    set.insert(0);

    for com in [combi1, combi2, combi3].concat() {
        let mut prev = 0;
        for button in com {
            let value = button.apply(prev);
            set.insert(value);
            prev = value;
        }
    }

    Some(set.iter().sum())
}

#[derive(Hash, Clone, Copy, Debug, PartialEq, Eq)]
struct Operation {
    button: Button,
    value: i32,
}

impl Operation {
    fn run(self) -> i32 {
        self.button.apply(self.value)
    }
}

pub fn part_two(input: &str) -> Option<i32> {
    let buttons = parse_buttons.parse(input).unwrap();

    let mut stack = vec![];
    let mut visited: HashSet<Operation> = HashSet::new();
    let mut values: HashSet<i32> = HashSet::new();

    for button in &buttons {
        stack.push(Operation {
            value: 0,
            button: *button,
        });
    }

    while let Some(operation) = stack.pop() {
        if !visited.contains(&operation) {
            let result = operation.run();
            if result < 10000 {
                values.insert(result);
                for button in &buttons {
                    stack.push(Operation {
                        value: result,
                        button: *button,
                    });
                }
            }

            visited.insert(operation.clone());
        }
    }

    Some(values.iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_octal() {
        assert_eq!(format!("{:o}", 123), "173");
    }

    #[test]
    fn test_replace() {
        let mut input = "[3->4]";

        let output = parse_button.parse_next(&mut input).unwrap();
        assert_eq!(output, Button::Replace(3, 4));
    }

    #[test]
    fn test_value() {
        let mut input = "[3]";

        let output = parse_button.parse_next(&mut input).unwrap();
        assert_eq!(output, Button::Value(3));
    }

    #[test]
    fn test_multiply() {
        let mut input = "[*3]";

        let output = parse_button.parse_next(&mut input).unwrap();
        assert_eq!(output, Button::Multiply(3));
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
