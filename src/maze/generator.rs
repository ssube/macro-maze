use super::grid::{CellType, MazeGrid};

/// Simple LCG random number generator (no external dependency needed).
struct Rng {
    state: u64,
}

impl Rng {
    fn new(seed: u64) -> Self {
        Self {
            state: seed.wrapping_add(1),
        }
    }

    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.state >> 33
    }

    /// Shuffle a slice in-place using Fisher-Yates.
    fn shuffle<T>(&mut self, slice: &mut [T]) {
        for i in (1..slice.len()).rev() {
            let j = (self.next() as usize) % (i + 1);
            slice.swap(i, j);
        }
    }
}

/// Generate a maze using the recursive backtracker algorithm (iterative with explicit stack).
/// `logical_w` and `logical_h` are the number of passages in each dimension.
/// The resulting grid has dimensions (2*logical_w + 1) x (2*logical_h + 1).
pub fn generate(logical_w: usize, logical_h: usize, seed: u64) -> MazeGrid {
    let grid_w = logical_w * 2 + 1;
    let grid_h = logical_h * 2 + 1;
    let mut grid = MazeGrid::new(grid_w, grid_h);
    let mut rng = Rng::new(seed);

    // Carve starting cell
    let start_x = 1;
    let start_y = 1;
    grid.set(start_x, start_y, CellType::Passage);

    // Stack-based iterative backtracker
    let mut stack: Vec<(usize, usize)> = vec![(start_x, start_y)];

    while let Some(&(cx, cy)) = stack.last() {
        // Find unvisited logical neighbors (2 cells away)
        let mut neighbors = Vec::new();
        if cx >= 2 && grid.get(cx - 2, cy) == CellType::Wall {
            neighbors.push((cx - 2, cy));
        }
        if cx + 2 < grid_w && grid.get(cx + 2, cy) == CellType::Wall {
            neighbors.push((cx + 2, cy));
        }
        if cy >= 2 && grid.get(cx, cy - 2) == CellType::Wall {
            neighbors.push((cx, cy - 2));
        }
        if cy + 2 < grid_h && grid.get(cx, cy + 2) == CellType::Wall {
            neighbors.push((cx, cy + 2));
        }

        if neighbors.is_empty() {
            stack.pop();
        } else {
            rng.shuffle(&mut neighbors);
            let (nx, ny) = neighbors[0];

            // Carve the wall between current and neighbor
            let wall_x = (cx + nx) / 2;
            let wall_y = (cy + ny) / 2;
            grid.set(wall_x, wall_y, CellType::Passage);
            grid.set(nx, ny, CellType::Passage);

            stack.push((nx, ny));
        }
    }

    grid
}
