use itertools::Itertools;
use pathfinding::prelude::dijkstra;

advent_of_code::solution!(10);

#[derive(Debug, Clone)]
struct Map {
    cells: Vec<Vec<Cell>>,
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
struct Position {
    x: usize,
    y: usize,
}

impl Position {
    fn go(&self, direction: &Direction) -> Option<Self> {
        match direction {
            Direction::Up => self.y.checked_sub(1).map(|y| Self { x: self.x, y }),
            Direction::Down => self.y.checked_add(1).map(|y| Self { x: self.x, y }),
            Direction::Left => self.x.checked_sub(1).map(|x| Self { x, y: self.y }),
            Direction::Right => self.x.checked_add(1).map(|x| Self { x, y: self.y }),
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone)]
struct Robot {
    position: Position,
}

#[derive(Debug, Clone, Copy, Hash)]
enum Cell {
    Crystal,
    Path,
    Shelter,
}

fn find(map: &Map, start: &Position) -> Option<i32> {
    let result = dijkstra(
        start,
        |p| {
            let a = [
                p.go(&Direction::Up),
                p.go(&Direction::Down),
                p.go(&Direction::Left),
                p.go(&Direction::Right),
            ]
            .into_iter()
            .filter_map(|op| op)
            .filter(|p| {
                let neighbor = map.cells.get(p.y).and_then(|row| row.get(p.x));
                matches!(neighbor, Some(Cell::Path)) || matches!(neighbor, Some(Cell::Shelter))
            })
            .map(|p| (p, 1))
            .collect_vec();

            a
        },
        |p| {
            let neighbor = map.cells.get(p.y).and_then(|row| row.get(p.x));
            matches!(neighbor, Some(Cell::Shelter))
        },
    );

    result.map(|r| r.1)
}

struct Stage {
    map: Map,
    robots: Vec<Robot>,
}

impl Stage {
    fn new(input: &str) -> Self {
        let mut robots = vec![];
        let map = Map {
            cells: input
                .lines()
                .enumerate()
                .map(|(y, line)| {
                    line.chars()
                        .enumerate()
                        .map(|(x, c)| match c {
                            '#' => Cell::Crystal,
                            '.' => Cell::Path,
                            'S' => Cell::Shelter,
                            '@' => {
                                robots.push(Robot {
                                    position: Position { x, y },
                                });
                                Cell::Path
                            }
                            _ => panic!("unknown char: {}", c),
                        })
                        .collect()
                })
                .collect(),
        };

        Self { robots, map }
    }
}

pub fn part_one(input: &str) -> Option<i64> {
    let stages = input.split("\n\n").map(Stage::new).collect_vec();

    Some(
        stages
            .iter()
            .map(|stage| {
                stage
                    .robots
                    .iter()
                    .filter_map(|robot| find(&stage.map, &robot.position))
                    .map(|l| l as i64)
                    .sum::<i64>()
            })
            .product(),
    )
}

pub fn part_two(_input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(48384));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
