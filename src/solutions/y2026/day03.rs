use crate::common::io::read_file;
use crate::common::{Grid, Point};

pub fn run(file_path: &str) -> (usize, usize) {
    let tree_grid = parse_grid(&read_file(file_path));

    count_squares(&tree_grid)
}

fn parse_grid(input: &str) -> Grid<bool> {
    Grid::new_from_cells(
        input
            .lines()
            .map(|s| s.chars().map(|c| c == '#').collect())
            .collect(),
    )
}

fn count_squares(grid: &Grid<bool>) -> (usize, usize) {
    let mut trees: Vec<Vec<Point>> = vec![Vec::new(); grid.num_rows as usize];
    for tree in grid.find(&true) {
        trees[tree.i as usize].push(tree);
    }

    let mut num_rotated = 0;
    let mut num_straight = 0;
    let last_row = grid.num_rows - 1;

    for &cur in trees.iter().flatten() {
        for n_i in cur.i..=(cur.i + cur.j).min(last_row) {
            let max_n_j = cur.j + (last_row - n_i);
            for &neigh in trees[n_i as usize]
                .iter()
                .rev()
                .take_while(|n| n.j > cur.j)
                .filter(|n| n.j <= max_n_j)
            {
                let side = neigh - cur;
                let rot = side.rotated_clockwise();
                let diff = (grid.get(&(neigh + rot)) & grid.get(&(cur + rot))) as usize;

                num_rotated += diff;
                if side.i == 0 {
                    num_straight += diff;
                }
            }
        }
    }

    (num_straight, num_rotated)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_1_examples() {
        let test_cases = [
            (vec!["#...#", ".....", ".....", ".....", "#...#"], 1),
            (vec![".#..#", ".....", ".....", ".#..#", "....."], 1),
            (vec![".....", ".....", ".##..", ".##..", "....."], 1),
            (vec!["#.###", ".##.#", "##.##", ".#.#.", ".##.#"], 1),
            (vec!["#..#", ".##.", ".##.", "#..#"], 2),
            (vec!["#.#.#", ".....", "#.#.#", ".....", "#.#.#"], 5),
            (vec!["#####", "#####", "#####", "#####", "#####"], 30),
        ];
        for (input, expected) in test_cases {
            let input = input.join("\n");
            assert_eq!(
                count_squares(&parse_grid(&input)).0,
                expected,
                "input:\n{input}"
            );
        }
    }

    #[test]
    fn part_2_examples() {
        let test_cases = [
            (
                vec![
                    "#..#..#", ".......", ".......", "#..#..#", ".......", ".......", "#..#..#",
                ],
                6,
            ),
            (
                vec![
                    "..#....", "....#..", ".#....#", "...#...", "#....#.", "..#....", "....#..",
                ],
                6,
            ),
            (
                vec![
                    "#######", "#######", "#######", "#######", "#######", "#######", "#######",
                ],
                196,
            ),
            (vec![".#...", "....#", ".....", "#....", "...#."], 1),
            (vec!["#.###", ".##.#", "##.##", ".#.#.", ".##.#"], 5),
        ];
        for (input, expected) in test_cases {
            let input = input.join("\n");
            assert_eq!(
                count_squares(&parse_grid(&input)).1,
                expected,
                "input:\n{input}"
            );
        }
    }
}
