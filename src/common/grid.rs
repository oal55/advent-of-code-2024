use super::point::Point;

pub struct Grid<T> {
    cells: Vec<Vec<T>>,
    pub num_rows: i32,
    pub num_cols: i32,
}

pub struct GridIterator<'a, T> {
    grid: &'a Grid<T>,
    i: i32,
    j: i32,
}

impl<T: std::cmp::PartialEq> Grid<T> {
    pub fn enumerate_iter(&self) -> GridIterator<'_, T> {
        GridIterator { grid: self, i: 0, j: 0 }
    }

    pub fn new_from_cells(cells: Vec<Vec<T>>) -> Self {
        let (num_rows, num_cols) = (cells.len() as i32, cells[0].len() as i32);
        Grid { cells, num_rows, num_cols }
    }

    // pub fn new_filled(num_rows: i32, num_cols: i32, val: T) -> Self
    // where
    //     T: Clone,
    // {
    //     let cells = vec![vec![val; num_cols as usize]; num_rows as usize];
    //     let (num_rows, num_cols) = (cells.len() as i32, cells[0].len() as i32);
    //     Grid { cells, num_rows, num_cols }
    // }

    pub fn get_nicely(&self, p: &Point) -> Option<&T> {
        self.contains(p).then(|| &self.cells[p.i as usize][p.j as usize])
    }

    pub fn get(&self, p: &Point) -> &T {
        &self.cells[p.i as usize][p.j as usize]
    }

    pub fn get_mut(&mut self, p: &Point) -> &mut T {
        &mut self.cells[p.i as usize][p.j as usize]
    }

    pub fn set(&mut self, p: &Point, val: T) {
        self.cells[p.i as usize][p.j as usize] = val;
    }

    pub fn contains(&self, p: &Point) -> bool {
        0 <= p.i && p.i < self.num_rows && 0 <= p.j && p.j < self.num_cols
    }

    pub fn points(&self) -> impl Iterator<Item = Point> {
        let (num_rows, num_cols) = (self.num_rows, self.num_cols);
        (0..num_rows).flat_map(move |i| (0..num_cols).map(move |j| Point { i, j }))
    }

    // pub fn flatten(&self) -> impl Iterator<Item = &T> {
    //     self.cells.iter().flat_map(|row| row.iter())
    // }

    // Assumes that p denotes a cell inside the grid
    pub fn flat_idx(&self, p: Point) -> usize {
        (p.i * self.num_cols + p.j) as usize
    }

    pub fn find(&self, target_val: &T) -> Vec<Point> {
        self.cells
            .iter()
            .enumerate()
            .flat_map(|(i, row)| {
                row.iter()
                    .enumerate()
                    .filter(|(_, val)| *val == target_val)
                    .map(move |(j, _)| Point { i: i as i32, j: j as i32 })
            })
            .collect()
    }

    pub fn find_func(&self, include: fn(&T) -> bool) -> Vec<Point> {
        self.cells
            .iter()
            .enumerate()
            .flat_map(|(i, row)| {
                row.iter()
                    .enumerate()
                    .filter(|(_, val)| include(val))
                    .map(move |(j, _)| Point { i: i as i32, j: j as i32 })
            })
            .collect()
    }

    pub fn find_single(&self, target_val: &T) -> Point {
        let indices = self.find(target_val);
        if indices.len() != 1 {
            panic!("Expected to see find exactly one cell with target value. Found {:?}", {
                indices
            })
        }
        indices[0]
    }

    #[allow(dead_code)] // Exists for tests
    pub fn get_cells(&self) -> &Vec<Vec<T>> {
        &self.cells
    }
}

impl<'a, T: PartialEq + Clone + Copy> Iterator for GridIterator<'a, T> {
    type Item = (Point, T);

    fn next(&mut self) -> Option<Self::Item> {
        if self.i == self.grid.num_rows {
            return None;
        }

        let p = Point { i: self.i, j: self.j };
        let ret = self.grid.get(&p);
        self.j += 1;
        if self.j >= self.grid.num_cols {
            self.j = 0;
            self.i += 1;
        }
        Some((p, *ret))
    }
}
