use std::collections::HashMap;

use itertools::Itertools;

advent_of_code::solution!(1);

fn make_count_map<'a>(v: &'a [&'a str]) -> HashMap<&'a str, usize> {
    let mut map = HashMap::new();

    for &el in v.into_iter() {
        *map.entry(el).or_insert(0) += 1;
    }

    map
}

pub fn part_one(input: &str) -> Option<usize> {
    let numbers = input.lines().collect_vec();
    let map = make_count_map(&numbers);

    let mut sorted = map.iter().sorted_by(|a, b| b.1.cmp(&a.1));

    let a = sorted.next().unwrap().0.parse::<usize>().unwrap();
    let b = sorted.next().unwrap().0.parse::<usize>().unwrap();
    let c = sorted.next().unwrap().0.parse::<usize>().unwrap();

    Some(a * b * c)
}

pub fn part_two(input: &str) -> Option<usize> {
    let numbers = input.lines().collect_vec();
    let map = make_count_map(&numbers);

    let mut sorted = map.iter().sorted_by(|a, b| a.1.cmp(&b.1));

    let a = sorted.next().unwrap().0.parse::<usize>().unwrap();
    let b = sorted.next().unwrap().0.parse::<usize>().unwrap();
    let c = sorted.next().unwrap().0.parse::<usize>().unwrap();

    Some(a * b * c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
