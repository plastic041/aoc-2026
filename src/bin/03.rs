use std::fmt::Display;

use itertools::Itertools;

advent_of_code::solution!(3);

#[derive(Debug, PartialEq, Eq)]
enum Cell {
    /// `#`
    Tree,
    /// `.`
    Ground,
}

impl Display for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", if *self == Cell::Tree { "#" } else { "." })
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let grid = input
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '#' => Cell::Tree,
                    '.' => Cell::Ground,
                    _ => panic!("unknown cell"),
                })
                .collect_vec()
        })
        .collect_vec();

    let row_size = grid.len();
    let col_size = grid[0].len();

    let mut count = 0;

    for y1 in 0..row_size {
        for x1 in 0..col_size {
            let tl = &grid.get(y1).and_then(|r| r.get(x1));
            if let Some(Cell::Tree) = tl {
                for x2 in x1 + 1..col_size {
                    let tr = &grid.get(y1).and_then(|r| r.get(x2));
                    if let Some(Cell::Tree) = tr {
                        let diff = x2 - x1;
                        let y2 = y1 + diff;
                        let bl = &grid.get(y2).and_then(|r| r.get(x1));

                        if let Some(Cell::Tree) = bl {
                            let br = &grid.get(y2).and_then(|r| r.get(x2));
                            if let Some(Cell::Tree) = br {
                                count += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    Some(count)
}

pub fn part_two(input: &str) -> Option<u64> {
    let grid = input
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '#' => Cell::Tree,
                    '.' => Cell::Ground,
                    _ => panic!("unknown cell"),
                })
                .collect_vec()
        })
        .collect_vec();

    let row_size = grid.len();
    let col_size = grid[0].len();

    let mut count = 0;

    for y1 in 0..row_size {
        for x1 in 0..col_size {
            let tl = &grid.get(y1).and_then(|r| r.get(x1));
            if let Some(Cell::Tree) = tl {
                for x2 in x1 + 1..col_size {
                    let tr = &grid.get(y1).and_then(|r| r.get(x2));
                    if let Some(Cell::Tree) = tr {
                        let diff = x2 - x1;
                        let y2 = y1 + diff;
                        let bl = &grid.get(y2).and_then(|r| r.get(x1));

                        if let Some(Cell::Tree) = bl {
                            let br = &grid.get(y2).and_then(|r| r.get(x2));
                            if let Some(Cell::Tree) = br {
                                count += 1;
                            }
                        }
                    }
                }

                for y2 in y1 + 1..row_size {
                    for x2 in x1 + 1..col_size {
                        let dx = x2 - x1;
                        let dy = y2 - y1;
                        let tr = &grid.get(y1 + dy).and_then(|r| r.get(x1 + dx));
                        let bl = &grid
                            .get(y1 + dx)
                            .and_then(|r| x1.checked_sub(dy).and_then(|i| r.get(i)));
                        let br = &grid
                            .get(y1 + dx + dy)
                            .and_then(|r| x1.checked_sub(dy).and_then(|i| r.get(i + dx)));
                        if [tr, bl, br]
                            .iter()
                            .all(|c| c.is_some_and(|c| *c == Cell::Tree))
                        {
                            count += 1
                        }
                    }
                }
            }
        }
    }

    Some(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(
            "#.###
.##.#
##.##
.#.#.
.##.#",
        );
        assert_eq!(result, Some(1));

        let result = part_one(
            ".##..
.##.#
.....
#.##.
..##.",
        );
        assert_eq!(result, Some(2));

        let result = part_one(
            "#.#.#
.....
#.#.#
.....
#.#.#",
        );
        assert_eq!(result, Some(5));

        let result = part_one(
            "#####
#####
#####
#####
#####",
        );
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(
            "....#..
.......
#......
.......
......#
.......
..#....",
        );
        assert_eq!(result, Some(1));

        let result = part_two(
            "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
        );
        assert_eq!(result, Some(6));

        let result = part_two(
            "#######
#######
#######
#######
#######
#######
#######",
        );
        assert_eq!(result, Some(196));
    }
}
