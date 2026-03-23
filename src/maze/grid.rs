/// Thin-wall maze representation where walls occupy full cells.
/// Odd-indexed cells (1,3,5,...) are potential passages.
/// Even-indexed cells are always walls (borders/pillars).
/// A grid of width W and height H gives a (W/2) x (H/2) logical maze.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CellType {
    Wall,
    Passage,
}

pub struct MazeGrid {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<CellType>,
}

impl MazeGrid {
    pub fn new(width: usize, height: usize) -> Self {
        // Ensure odd dimensions for thin-wall representation
        let w = if width % 2 == 0 { width + 1 } else { width };
        let h = if height % 2 == 0 { height + 1 } else { height };
        Self {
            width: w,
            height: h,
            cells: vec![CellType::Wall; w * h],
        }
    }

    pub fn get(&self, x: usize, y: usize) -> CellType {
        if x >= self.width || y >= self.height {
            return CellType::Wall;
        }
        self.cells[y * self.width + x]
    }

    pub fn set(&mut self, x: usize, y: usize, val: CellType) {
        if x < self.width && y < self.height {
            self.cells[y * self.width + x] = val;
        }
    }

    pub fn is_passage(&self, x: usize, y: usize) -> bool {
        self.get(x, y) == CellType::Passage
    }

    /// Returns all passage cells adjacent to (x,y) that are passages.
    pub fn passage_neighbors(&self, x: usize, y: usize) -> Vec<(usize, usize)> {
        let mut result = Vec::new();
        if x >= 1 && self.is_passage(x - 1, y) {
            result.push((x - 1, y));
        }
        if x + 1 < self.width && self.is_passage(x + 1, y) {
            result.push((x + 1, y));
        }
        if y >= 1 && self.is_passage(x, y - 1) {
            result.push((x, y - 1));
        }
        if y + 1 < self.height && self.is_passage(x, y + 1) {
            result.push((x, y + 1));
        }
        result
    }

    /// Count how many of the 4 cardinal neighbors are passages.
    pub fn passage_neighbor_count(&self, x: usize, y: usize) -> usize {
        let mut count = 0;
        if x >= 1 && self.is_passage(x - 1, y) {
            count += 1;
        }
        if x + 1 < self.width && self.is_passage(x + 1, y) {
            count += 1;
        }
        if y >= 1 && self.is_passage(x, y - 1) {
            count += 1;
        }
        if y + 1 < self.height && self.is_passage(x, y + 1) {
            count += 1;
        }
        count
    }

    /// Find all dead ends (passage cells with exactly one passage neighbor).
    pub fn dead_ends(&self) -> Vec<(usize, usize)> {
        let mut result = Vec::new();
        for y in 0..self.height {
            for x in 0..self.width {
                if self.is_passage(x, y) && self.passage_neighbor_count(x, y) == 1 {
                    result.push((x, y));
                }
            }
        }
        result
    }

    /// Find all intersections (passage cells with 3+ passage neighbors).
    pub fn intersections(&self) -> Vec<(usize, usize)> {
        let mut result = Vec::new();
        for y in 0..self.height {
            for x in 0..self.width {
                if self.is_passage(x, y) && self.passage_neighbor_count(x, y) >= 3 {
                    result.push((x, y));
                }
            }
        }
        result
    }
}
