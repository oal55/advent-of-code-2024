use std::collections::{VecDeque};

use crate::common::{Direction, Grid, Point, io::read_file_as_2d_chars};

const ROLL_OF_PAPER: char = '@';
const EMPTY_SPACE: char = '.';

pub fn run(file_path: &str) -> (usize, usize) {
    let mut grid = Grid::new_from_cells(read_file_as_2d_chars(file_path));

    let seeds = find_seeds(&grid);
    let num_collected = sweep_grid(&mut grid, &seeds);

    (seeds.len(), num_collected)
}

// initial set of points for BFS sweep
fn find_seeds(grid: &Grid<char>) -> Vec<Point> {
    grid.enumerate_iter()
        .filter(|(p, cell)| {
            if *cell != ROLL_OF_PAPER {
                return false;
            }
            paper_neighbors(&grid, p).len() < 4
        })
        .map(|(p, _)| p)
        .collect()
}

fn sweep_grid(grid: &mut Grid<char>, seeds: &Vec<Point>) -> usize {
    let mut q_paper_rolls: VecDeque<Point> = VecDeque::from_iter(seeds.iter().copied());
    seeds.iter().for_each(|p| grid.set(p, EMPTY_SPACE));

    let mut num_collected = seeds.len();
    while !q_paper_rolls.is_empty() {
        let p_cur = q_paper_rolls.pop_front().unwrap();

        for neighbor in paper_neighbors(&grid, &p_cur) {
            if paper_neighbors(&grid, &neighbor).len() < 4 {
                q_paper_rolls.push_back(neighbor);
                grid.set(&neighbor, EMPTY_SPACE);
                num_collected += 1;
            }
        }
    }
    num_collected
}

fn paper_neighbors(grid: &Grid<char>, p: &Point) -> Vec<Point> {
    Direction::ALL_DIRS.iter().copied()
        .map(|d| *p + d)
        .filter(|neighbor| {
            grid.contains(&neighbor) && (*grid.get(&neighbor) == ROLL_OF_PAPER)
        })
        .collect::<Vec<_>>()
}