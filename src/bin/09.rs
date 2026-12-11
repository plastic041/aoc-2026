use itertools::Itertools;
use std::{collections::HashSet, fmt::Display};

advent_of_code::solution!(9);

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
struct Position {
    x: usize,
    y: usize,
}

impl Display for Position {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}, {}", self.x, self.y)
    }
}

impl Position {
    fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }

    fn go(&self, direction: &Direction) -> Option<Self> {
        match direction {
            Direction::Up => self.y.checked_sub(1).map(|y| Self { x: self.x, y }),
            Direction::Down => self.y.checked_add(1).map(|y| Self { x: self.x, y }),
            Direction::Left => self.x.checked_sub(1).map(|x| Self { x, y: self.y }),
            Direction::Right => self.x.checked_add(1).map(|x| Self { x, y: self.y }),
        }
    }

    fn factor(&self) -> u64 {
        (1 + self.x * 1000 + self.y).try_into().unwrap()
    }
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Display for Direction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Direction::Up => "U",
                Direction::Down => "D",
                Direction::Left => "L",
                Direction::Right => "R",
            }
        )
    }
}

impl Direction {
    fn opposite(&self) -> Self {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}

#[derive(Debug, Clone, Hash)]
struct Grid {
    cells: Vec<Cell>,
    /// x size
    cols: usize,
    /// y size
    rows: usize,
}

#[derive(Debug, Clone, Copy, Hash)]
struct Openness {
    up: bool,
    down: bool,
    left: bool,
    right: bool,
}

impl Openness {
    fn new(up: bool, down: bool, left: bool, right: bool) -> Self {
        Self {
            up,
            down,
            left,
            right,
        }
    }

    /// up, down, left, right
    fn should_be(neighbors: &(CellState, CellState, CellState, CellState)) -> Option<Self> {
        let &(up, down, left, right) = neighbors;

        let up = match up {
            CellState::Trace(openness) => Some(openness.down),
            CellState::Wall => Some(false),
            CellState::Damaged => None,
        };
        let down = match down {
            CellState::Trace(openness) => Some(openness.up),
            CellState::Wall => Some(false),
            CellState::Damaged => None,
        };
        let left = match left {
            CellState::Trace(openness) => Some(openness.right),
            CellState::Wall => Some(false),
            CellState::Damaged => None,
        };
        let right = match right {
            CellState::Trace(openness) => Some(openness.left),
            CellState::Wall => Some(false),
            CellState::Damaged => None,
        };

        match (up, down, left, right) {
            (Some(false), Some(false), _, _) => Some(Self::new(false, false, true, true)),
            (Some(false), _, Some(false), _) => Some(Self::new(false, true, false, true)),
            (Some(false), _, _, Some(false)) => Some(Self::new(false, true, true, false)),
            (_, Some(false), Some(false), _) => Some(Self::new(true, false, false, true)),
            (_, Some(false), _, Some(false)) => Some(Self::new(true, false, true, false)),
            (_, _, Some(false), Some(false)) => Some(Self::new(true, true, false, false)),
            (Some(true), Some(true), _, _) => Some(Self::new(true, true, false, false)),
            (Some(true), _, Some(true), _) => Some(Self::new(true, false, true, false)),
            (Some(true), _, _, Some(true)) => Some(Self::new(true, false, false, true)),
            (_, Some(true), Some(true), _) => Some(Self::new(false, true, true, false)),
            (_, Some(true), _, Some(true)) => Some(Self::new(false, true, false, true)),
            (_, _, Some(true), Some(true)) => Some(Self::new(false, false, true, true)),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Hash)]
enum CellState {
    Trace(Openness),
    Wall,
    Damaged,
}

#[derive(Debug, Clone, Copy, Hash)]
struct Cell {
    position: Position,
    state: CellState,
}

impl Openness {
    fn parse(c: char) -> Self {
        match c {
            '|' => Self::new(true, true, false, false),
            '-' => Self::new(false, false, true, true),
            'F' => Self::new(false, true, false, true),
            '7' => Self::new(false, true, true, false),
            'L' => Self::new(true, false, false, true),
            'J' => Self::new(true, false, true, false),
            _ => panic!("unknown character: {}", c),
        }
    }

    // | takes 2 microseconds to print.
    // - takes 3 microseconds to print.
    // F takes 5 microseconds to print.
    // 7 takes 7 microseconds to print.
    // L takes 11 microseconds to print.
    // J takes 13 microseconds to print.
    fn time(&self) -> u64 {
        match (self.up, self.down, self.left, self.right) {
            (true, true, false, false) => 2,
            (false, false, true, true) => 3,
            (false, true, false, true) => 5,
            (false, true, true, false) => 7,
            (true, false, false, true) => 11,
            (true, false, true, false) => 13,
            _ => panic!("unknown openness for score: {}", self),
        }
    }
}

impl CellState {
    fn new(c: char) -> Self {
        match c {
            '#' => Self::Wall,
            '.' => Self::Damaged,
            r#else => Self::Trace(Openness::parse(r#else)),
        }
    }
}

impl Cell {
    fn new(c: char, position: Position) -> Self {
        Self {
            position,
            state: CellState::new(c),
        }
    }
}

impl Display for Openness {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match (self.up, self.down, self.left, self.right) {
                (true, true, false, false) => '│',
                (true, false, true, false) => '┘',
                (true, false, false, true) => '└',
                (false, true, true, false) => '┐',
                (false, true, false, true) => '┌',
                (false, false, true, true) => '─',
                _ => panic!("unknown state: {:?}", self),
            }
        )
    }
}

impl Display for CellState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CellState::Trace(openness) => openness.fmt(f),
            CellState::Wall => write!(f, "#"),
            CellState::Damaged => write!(f, "."),
        }
    }
}

impl Display for Grid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in self.cells.chunks(self.cols) {
            for cell in row {
                write!(f, "{}", cell.state)?;
            }
            writeln!(f)?;
        }

        Ok(())
    }
}

impl Grid {
    fn new(input: &str) -> Self {
        let lines = input.lines().collect_vec();
        let rows = lines.len();
        let cols = lines[0].len();

        let cells = lines
            .iter()
            .enumerate()
            .map(|(y, line)| {
                line.chars()
                    .enumerate()
                    .map(|(x, c)| Cell::new(c, Position::new(x, y)))
                    .collect_vec()
            })
            .flatten()
            .collect_vec();

        Self { cols, rows, cells }
    }

    fn get(&self, pos: &Position) -> Option<&Cell> {
        if pos.x < self.cols && pos.y < self.rows {
            self.cells.get(pos.y * self.cols + pos.x)
        } else {
            None
        }
    }

    fn set(&mut self, pos: &Position, cs: &CellState) {
        self.cells
            .get_mut(pos.y * self.cols + pos.x)
            .map(|c| c.state = *cs);
    }

    fn get_available_cell_count(&self) -> usize {
        self.cells
            .iter()
            .filter(|c| !matches!(c.state, CellState::Wall))
            .count()
    }

    fn neighbor_state(&self, pos: &Position, direction: &Direction) -> CellState {
        pos.go(direction)
            .and_then(|p| self.get(&p).map(|c| c.state))
            .unwrap_or(CellState::Wall)
    }

    fn neighbor(&self, pos: &Position, direction: &Direction) -> Option<&Cell> {
        pos.go(direction).and_then(|p| self.get(&p))
    }

    fn neighbors_state(&self, pos: &Position) -> (CellState, CellState, CellState, CellState) {
        [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ]
        .map(|dir| self.neighbor_state(pos, &dir))
        .into_iter()
        .collect_tuple()
        .unwrap()
    }

    fn damaged_neighbors(&self, pos: &Position) -> Vec<Cell> {
        [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ]
        .iter()
        .filter_map(|dir| self.neighbor(pos, &dir))
        .filter(|c| matches!(c.state, CellState::Damaged))
        .map(|c| c.clone())
        .collect()
    }

    fn valid_neighbors_count(&self, pos: &Position) -> usize {
        [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ]
        .iter()
        .filter_map(|dir| {
            let neighbor = self.neighbor_state(pos, &dir);
            let neighbors =
                matches!(neighbor, CellState::Wall) || matches!(neighbor, CellState::Trace(_));
            return neighbors.then_some(|| 0);
        })
        .count()
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut grid = Grid::new(input);

    let binding = grid.clone();
    let mut candidates = binding
        .cells
        .into_iter()
        .filter(|cell| {
            matches!(cell.state, CellState::Damaged)
                && grid.valid_neighbors_count(&cell.position) >= 2
        })
        .collect_vec();

    while let Some(candidate) = candidates.pop() {
        let neighbors_state = grid.neighbors_state(&candidate.position);
        let should_be = Openness::should_be(&neighbors_state);
        if let Some(should_be) = should_be {
            grid.set(&candidate.position, &CellState::Trace(should_be));
            let mut neighbors = grid.damaged_neighbors(&candidate.position);
            candidates.append(&mut neighbors);
        }
    }

    Some(
        grid.cells
            .iter()
            .map(|cell| match cell.state {
                CellState::Trace(openness) => openness.time() * cell.position.factor(),
                CellState::Wall => 0,
                CellState::Damaged => 0,
            })
            .sum(),
    )
}

fn is_valid(grid: &Grid, start: &Cell) -> bool {
    let mut visited_positions: HashSet<Position> = HashSet::with_capacity(grid.cols * grid.rows);

    let mut stack: Vec<(Cell, Option<Direction>)> = Vec::with_capacity(grid.cols * grid.rows);
    stack.push((start.clone(), None));

    while let Some((cell, from_dir)) = stack.pop() {
        if let CellState::Trace(current_openness) = cell.state {
            println!("trying {}({})", cell.state, cell.position);
            println!("{}", grid);
            visited_positions.insert(cell.position);

            let neighbors = [
                Direction::Up,
                Direction::Down,
                Direction::Left,
                Direction::Right,
            ]
            .iter()
            .filter(|d| from_dir.map_or(true, |fd| fd.opposite() != **d))
            .filter_map(|dir| grid.neighbor(&cell.position, &dir).map(|c| (c, dir)))
            .map(|c| c.clone())
            .collect_vec();

            for (neighbor, dir) in neighbors {
                if neighbor.position == start.position {
                    if let CellState::Trace(neighbor_openness) = neighbor.state {
                        if let Direction::Up = dir {
                            if neighbor_openness.down && current_openness.up {
                                println!(
                                    "{} -> {}, {:?} - {}",
                                    cell.position, neighbor.position, from_dir, dir
                                );
                                println!("cell count: {}", grid.get_available_cell_count());
                                println!("visited len: {}", visited_positions.len());
                                println!("{}", grid);
                                return grid.get_available_cell_count() == visited_positions.len();
                            }
                        } else if let Direction::Down = dir {
                            if neighbor_openness.up && current_openness.down {
                                println!(
                                    "{} -> {}, {:?} - {}",
                                    cell.position, neighbor.position, from_dir, dir
                                );
                                println!("cell count: {}", grid.get_available_cell_count());
                                println!("visited len: {}", visited_positions.len());
                                println!("{}", grid);
                                return grid.get_available_cell_count() == visited_positions.len();
                            }
                        } else if let Direction::Left = dir {
                            if neighbor_openness.right && current_openness.left {
                                println!(
                                    "{} -> {}, {:?} - {}",
                                    cell.position, neighbor.position, from_dir, dir
                                );
                                println!("cell count: {}", grid.get_available_cell_count());
                                println!("visited len: {}", visited_positions.len());
                                println!("{}", grid);
                                return grid.get_available_cell_count() == visited_positions.len();
                            }
                        } else {
                            if neighbor_openness.left && current_openness.right {
                                println!(
                                    "{} -> {}, {:?} - {}",
                                    cell.position, neighbor.position, from_dir, dir
                                );
                                println!("cell count: {}", grid.get_available_cell_count());
                                println!("visited len: {}", visited_positions.len());
                                println!("{}", grid);
                                return grid.get_available_cell_count() == visited_positions.len();
                            }
                        }
                    }
                }

                if let CellState::Trace(neighbor_openness) = neighbor.state {
                    if let Direction::Up = dir {
                        if neighbor_openness.down != current_openness.up {
                            return false;
                        }
                    } else if let Direction::Down = dir {
                        if neighbor_openness.up != current_openness.down {
                            return false;
                        }
                    } else if let Direction::Left = dir {
                        if neighbor_openness.right != current_openness.left {
                            return false;
                        }
                    } else {
                        if neighbor_openness.left != current_openness.right {
                            return false;
                        }
                    }
                } else if let CellState::Wall = neighbor.state {
                    if let Direction::Up = dir {
                        if current_openness.up {
                            return false;
                        }
                    } else if let Direction::Down = dir {
                        if current_openness.down {
                            return false;
                        }
                    } else if let Direction::Left = dir {
                        if current_openness.left {
                            return false;
                        }
                    } else if let Direction::Right = dir {
                        if current_openness.right {
                            return false;
                        }
                    }
                }

                if !visited_positions.contains(&neighbor.position) {
                    if let CellState::Trace(neighbor_openness) = neighbor.state {
                        match dir {
                            Direction::Up => {
                                if neighbor_openness.down && current_openness.up {
                                    stack.push((*neighbor, Some(Direction::Up)));
                                }
                            }
                            Direction::Down => {
                                if neighbor_openness.up && current_openness.down {
                                    stack.push((*neighbor, Some(Direction::Down)));
                                }
                            }
                            Direction::Left => {
                                if neighbor_openness.right && current_openness.left {
                                    stack.push((*neighbor, Some(Direction::Left)));
                                }
                            }
                            Direction::Right => {
                                if neighbor_openness.left && current_openness.right {
                                    stack.push((*neighbor, Some(Direction::Right)));
                                }
                            }
                        }
                    }
                }
            }
        };
    }

    true
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut grid = Grid::new(input);

    let binding = grid.clone();
    let mut candidates = binding
        .cells
        .into_iter()
        .filter(|cell| {
            matches!(cell.state, CellState::Damaged)
                && grid.valid_neighbors_count(&cell.position) >= 2
        })
        .collect_vec();

    while let Some(candidate) = candidates.pop() {
        let neighbors_state = grid.neighbors_state(&candidate.position);
        let should_be = Openness::should_be(&neighbors_state);
        if let Some(should_be) = should_be {
            grid.set(&candidate.position, &CellState::Trace(should_be));
            let mut neighbors = grid.damaged_neighbors(&candidate.position);
            candidates.append(&mut neighbors);
        }
    }

    let mut stack: Vec<Cell> = Vec::with_capacity(grid.cols * grid.rows);

    let damaged_positions: HashSet<Position> = grid
        .cells
        .iter()
        .filter(|c| matches!(c.state, CellState::Damaged))
        .map(|c| c.position)
        .collect();

    let position = damaged_positions.iter().next().unwrap();
    stack.push(Cell::new('-', *position));
    stack.push(Cell::new('L', *position));
    stack.push(Cell::new('J', *position));
    stack.push(Cell::new('7', *position));
    stack.push(Cell::new('F', *position));
    stack.push(Cell::new('|', *position));

    // for damaged_position in damaged_positions {
    //     stack.push(Cell::new('-', damaged_position));
    //     stack.push(Cell::new('L', damaged_position));
    //     stack.push(Cell::new('J', damaged_position));
    //     stack.push(Cell::new('7', damaged_position));
    //     stack.push(Cell::new('F', damaged_position));
    //     stack.push(Cell::new('|', damaged_position));
    // }

    let mut solutions = vec![];

    // let cell = stack.pop().unwrap();
    // println!("trying {}({})", cell.state, cell.position);
    // if let Some(c) = grid.get(&cell.position) {
    //     if let CellState::Damaged = c.state {
    //         solutions.push(cell);
    //         grid.set(&cell.position, &cell.state);
    //         if !is_valid(&grid, &cell) {
    //             println!("{}({}) is not okay", cell.state, cell.position);
    //             solutions.pop();
    //             grid.set(&cell.position, &CellState::Damaged);
    //         }
    //     }
    // }

    let mut visited = HashSet::new();

    while let Some(cell) = stack.pop() {
        println!("loop");
        println!("{}", grid);
        if !visited.contains(&cell.position) {
            if let Some(c) = grid.get(&cell.position) {
                if let CellState::Damaged = c.state {
                    solutions.push(cell);
                    grid.set(&cell.position, &cell.state);
                    if is_valid(&grid, &cell) {
                        println!("trying next");
                        visited.insert(cell.position);

                        let neighbors = grid.damaged_neighbors(&cell.position);
                        for neighbor in neighbors {
                            stack.push(Cell::new('-', neighbor.position));
                            stack.push(Cell::new('L', neighbor.position));
                            stack.push(Cell::new('J', neighbor.position));
                            stack.push(Cell::new('7', neighbor.position));
                            stack.push(Cell::new('F', neighbor.position));
                            stack.push(Cell::new('|', neighbor.position));
                        }
                    } else {
                        visited.remove(&cell.position);
                        println!("{}({}) is not okay", cell.state, cell.position);
                        solutions.pop();
                        grid.set(&cell.position, &CellState::Damaged);
                    }
                }
            }
            if damaged_positions.len() == solutions.len() {
                break;
            }
        }
    }

    println!("{}", grid);

    // Some(
    //     grid.cells
    //         .iter()
    //         .map(|cell| match cell.state {
    //             CellState::Trace(openness) => openness.time() * cell.position.factor(),
    //             CellState::Wall => 0,
    //             CellState::Damaged => 0,
    //         })
    //         .sum(),
    // )

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(1853455));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
