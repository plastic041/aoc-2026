use std::{collections::BTreeMap, fmt::Write, fs::File};

use winnow::{
    ModalResult, Parser,
    ascii::digit1,
    combinator::{separated, separated_pair},
};

advent_of_code::solution!(6);

fn parse_tos(input: &mut &str) -> ModalResult<Vec<i32>> {
    separated(1.., digit1.parse_to::<i32>(), ",").parse_next(input)
}

fn parse_line(input: &mut &str) -> ModalResult<(i32, Vec<i32>)> {
    separated_pair(digit1.parse_to(), "-", parse_tos).parse_next(input)
}

fn to_grpahviz(graph: &BTreeMap<i32, Vec<i32>>) -> String {
    let mut graphviz = String::new();
    writeln!(
        graphviz,
        r"graph Grid {{
  1 [style=filled, fillcolor=red]
  2 [style=filled, fillcolor=green]
  3 [style=filled, fillcolor=blue]
  2026 [style=filled, fillcolor=black]
"
    )
    .unwrap();

    for (from, tos) in graph {
        for to in tos {
            writeln!(graphviz, "  {from} -- {to}").unwrap();
        }
    }

    writeln!(graphviz, r"}}").unwrap();

    graphviz
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut graph = BTreeMap::new();
    let parsed_lines = input.lines().map(|mut line| parse_line(&mut line).unwrap());
    for (from, tos) in parsed_lines {
        graph.insert(from, tos);
    }
    let graphviz = to_grpahviz(&graph);

    let mut file = File::create("graphviz").unwrap();

    std::io::Write::write_all(&mut file, graphviz.as_bytes()).unwrap();
    None
}

pub fn part_two(_input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_part_one() {
        assert!(true)
    }

    #[test]
    fn test_part_two() {
        assert!(true)
    }
}
