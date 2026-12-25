use std::collections::VecDeque;

use crate::common::{io::read_file, Direction, Grid, Point};

const DIR_UP: u8 = 1;
const DIR_RIGHT: u8 = 2;
const DIR_DOWN: u8 = 4;
const DIR_LEFT: u8 = 8;

const DIRS: [u8; 4] = [DIR_UP, DIR_RIGHT, DIR_DOWN, DIR_LEFT];
const REVERSE_DIR: [u8; 9] = [0, 4, 8, 0, 1, 0, 0, 0, 2];

const PIPE_VERTICAL: u8 = DIR_UP | DIR_DOWN;
const PIPE_HOTIZONTAL: u8 = DIR_LEFT | DIR_RIGHT;
const PIPE_F: u8 = DIR_DOWN | DIR_RIGHT;
const PIPE_J: u8 = DIR_LEFT | DIR_UP;
const PIPE_7: u8 = DIR_LEFT | DIR_DOWN;
const PIPE_L: u8 = DIR_UP | DIR_RIGHT;

fn toggle(b: u8) -> u8 {
    0b1111 ^ b
}

#[derive(Debug, PartialEq, Copy, Clone)]
struct Cell {
    positive_dirs: u8,
    negative_dirs: u8,
}

impl Cell {
    fn from_byte(b: u8) -> Self {
        match b {
            b'.' => Cell { positive_dirs: 0, negative_dirs: 0 },
            b'#' => Cell { positive_dirs: 0, negative_dirs: 0b1111 },
            b'|' => Cell { positive_dirs: PIPE_VERTICAL, negative_dirs: PIPE_HOTIZONTAL },
            b'-' => Cell { positive_dirs: PIPE_HOTIZONTAL, negative_dirs: PIPE_VERTICAL },
            b'F' => Cell { positive_dirs: PIPE_F, negative_dirs: PIPE_J },
            b'7' => Cell { positive_dirs: PIPE_7, negative_dirs: PIPE_L },
            b'L' => Cell { positive_dirs: PIPE_L, negative_dirs: PIPE_7 },
            b'J' => Cell { positive_dirs: PIPE_J, negative_dirs: PIPE_F },
            _ => panic!("Bad byte: {b}"),
        }
    }

    fn try_resolve(&mut self) -> bool {
        if self.negative_dirs.count_ones() == 2 {
            self.positive_dirs = toggle(self.negative_dirs);
        } else if self.positive_dirs.count_ones() == 2 {
            self.negative_dirs = toggle(self.positive_dirs);
        }
        self.is_known()
    }

    fn is_known(&self) -> bool {
        0b1111 == self.negative_dirs ^ self.positive_dirs
    }

    fn is_dir_open(&self, dir: u8) -> bool {
        self.positive_dirs & dir > 0
    }
    fn is_dir_closed(&self, dir: u8) -> bool {
        self.negative_dirs & dir > 0
    }
    fn write_open(&mut self, dir: u8) {
        self.positive_dirs |= dir;
    }
    fn write_closed(&mut self, dir: u8) {
        self.negative_dirs |= dir;
    }

    fn printing_cost(&self, point: &Point) -> u64 {
        let coeff = match self.positive_dirs {
            PIPE_VERTICAL => 2,
            PIPE_HOTIZONTAL => 3,
            PIPE_F => 5,
            PIPE_7 => 7,
            PIPE_L => 11,
            PIPE_J => 13,
            0 => 0,
            _ => panic!("Bad cell: {:?}", self),
        };
        coeff * (1_000 * point.j + point.i + 1) as u64
    }

    fn to_string(self) -> String {
        match self.positive_dirs {
            PIPE_VERTICAL => "|".into(),
            PIPE_HOTIZONTAL => "-".into(),
            PIPE_F => "F".into(),
            PIPE_J => "J".into(),
            PIPE_7 => "7".into(),
            PIPE_L => "L".into(),
            0 => {
                if self.negative_dirs == 0b1111 {
                    "#".into()
                } else {
                    ".".into()
                }
            }
            _ => ".".into(),
        }
    }
}

pub fn run(file_path: &str) -> (u64, u64) {
    let input_text = read_file(file_path);

    (part1(&input_text), 0)
}

fn part1(input_text: &str) -> u64 {
    let mut grid = parse_grid(&input_text);
    write_negatives_from_neighbors(&mut grid);

    let mut total_cost = 0;
    let mut q = VecDeque::from(grid.find_func(|c| c.is_known()));
    while let Some(point) = q.pop_front() {
        // print!("{point} ");
        let cell = *grid.get(&point);
        total_cost += cell.printing_cost(&point);

        for (&dir_p, dir_byte) in Direction::ORTHOGONAL_DIRS.iter().zip(DIRS) {
            let neighbor_p = point + dir_p;
            if grid.contains(&neighbor_p) {
                let neighbor_cell = grid.get_mut(&neighbor_p);
                if neighbor_cell.is_known() {
                    continue;
                }
                if cell.is_dir_closed(dir_byte) {
                    neighbor_cell.write_closed(REVERSE_DIR[dir_byte as usize]);
                }
                if cell.is_dir_open(dir_byte) {
                    neighbor_cell.write_open(REVERSE_DIR[dir_byte as usize]);
                }

                if neighbor_cell.try_resolve() {
                    q.push_back(neighbor_p);
                }
            }
        }
    }

    println!("");
    for i in 0..grid.num_rows {
        for j in 0..grid.num_cols {
            print!("{}", grid.get(&Point { i, j }).to_string())
        }
        println!("");
    }

    total_cost
}

fn write_negatives_from_neighbors(grid: &mut Grid<Cell>) {
    for i_cell in grid.points() {
        for (&dir_p, dir_byte) in Direction::ORTHOGONAL_DIRS.iter().zip(DIRS) {
            if let Some(neighbor) = grid.get_nicely(&(i_cell + dir_p)) {
                if neighbor.is_dir_closed(REVERSE_DIR[dir_byte as usize]) {
                    grid.get_mut(&i_cell).write_closed(dir_byte);
                }
            } else {
                // not in grid means this direction is closed
                grid.get_mut(&i_cell).write_closed(dir_byte);
            }
        }
        grid.get_mut(&i_cell).try_resolve();
    }
}

fn parse_grid(input_text: &str) -> Grid<Cell> {
    let cells = input_text
        .lines()
        .map(|line| line.as_bytes().iter().map(|&b| Cell::from_byte(b)).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    Grid::new_from_cells(cells)
}
// --- Part Two ---
// It still isn't clear where the remaining damaged traces need to go, so you analyze the components on the other side of the mainboard. After some careful scrutiny (and accidentally poking yourself at least once with a particularly sharp bit of wire), you determine that the machine will only function if every trace on the board forms a single connected circuit.

// You'll need to deduce the shape of every damaged trace on the board so that all of the traces form a single giant closed loop. Consider again where the first example from above left off:

// F-7#F7
// L.....
// F..JF.
// L..7..
// F.....
// L-J#LJ
// You can repair the rest of the damaged traces to make a single closed loop like this:

// F-7#F7
// L7|FJ|
// FJLJFJ
// L7F7L7
// FJ|L7|
// L-J#LJ
// Printing the above mainboard would take 662985 microseconds.

// The larger example mainboard from above can be repaired like this:

// F7F-7F7F-7
// |||FJ||L7|
// ||||FJL-J|
// |LJLJF---J
// L--7#L---7
// F--JF-7F7|
// |F7#L7||||
// |||F7|LJLJ
// |||||L---7
// LJLJL----J
// This larger mainboard would take 2663193 microseconds to print.

// Figure out how to fully repair every damaged trace in the soft serve machine's mainboard. How many microseconds would it take to print?
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_1() {
        assert_eq!(part1(&["...", ".#.", "..."].join("\n")), 50104);
        assert_eq!(
            part1(&["...#..", "......", "F...F.", "L..7..", "......", "...#.."].join("\n")),
            290521
        );

        let larger_lines = [
            "..........",
            ".|.F..|...",
            "..|....-..",
            "...L.F-..J",
            "L...#...-.",
            ".....-...|",
            "..7#L..|..",
            "|.........",
            "..||..-.-.",
            "..........",
        ];
        assert_eq!(part1(&larger_lines.join("\n")), 1853455);
    }
}
