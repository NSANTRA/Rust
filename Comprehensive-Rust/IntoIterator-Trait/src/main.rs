#[derive(Debug)]
struct Grid {
    x_coords: Vec<usize>,
    y_coords: Vec<usize>,
}

struct GridIterator {
    grid: Grid,
    x_index: usize,
    y_index: usize,
}

struct GridIteratorRef<'a> {
    grid: &'a Grid,
    x_index: usize,
    y_index: usize,
}

impl IntoIterator for Grid {
    type Item = (usize, usize);
    type IntoIter = GridIterator;

    fn into_iter(self) -> GridIterator {
        GridIterator {
            grid: self,
            x_index: 0,
            y_index: 0,
        }
    }
}

impl<'a> IntoIterator for &'a Grid {
    type Item = (usize, usize);
    type IntoIter = GridIteratorRef<'a>;

    fn into_iter(self) -> GridIteratorRef<'a> {
        GridIteratorRef {
            grid: self,
            x_index: 0,
            y_index: 0,
        }
    }
}

impl<'a> Iterator for GridIteratorRef<'a> {
    type Item = (usize, usize);

    fn next(&mut self) -> Option<Self::Item> {
        if self.y_index >= self.grid.y_coords.len() {
            self.x_index += 1;
            self.y_index = 0
        }

        if self.x_index >= self.grid.x_coords.len() {
            return None;
        }

        let res: (usize, usize) = (
            self.grid.x_coords[self.x_index],
            self.grid.y_coords[self.y_index],
        );
        self.y_index += 1;
        Some(res)
    }
}

impl Iterator for GridIterator {
    type Item = (usize, usize);

    fn next(&mut self) -> Option<Self::Item> {
        if self.y_index >= self.grid.y_coords.len() {
            self.x_index += 1;
            self.y_index = 0;
        }

        if self.x_index >= self.grid.x_coords.len() {
            return None;
        }

        let res: (usize, usize) = (
            self.grid.x_coords[self.x_index],
            self.grid.y_coords[self.y_index],
        );
        self.y_index += 1;
        Some(res)
    }
}

fn main() {
    let grid = Grid {
        x_coords: vec![3, 5, 7, 9],
        y_coords: vec![10, 20, 30, 40],
    };

    for (x, y) in &grid {
        println!("point = {x}, {y}");
    }

    println!("Grid: {:#?}", grid);
}
