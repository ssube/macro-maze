use macroquad::prelude::*;
use std::collections::VecDeque;

use super::grid::MazeGrid;

pub const CELL_SIZE: f32 = 2.0;

/// Convert grid coordinates to world position (center of cell).
pub fn grid_to_world(gx: usize, gy: usize) -> Vec3 {
    vec3(gx as f32 * CELL_SIZE, 0.0, gy as f32 * CELL_SIZE)
}

pub struct AutoNavigator {
    /// Current path as grid coordinates.
    path: VecDeque<(usize, usize)>,
    /// Current cell in the path.
    pub current_cell: (usize, usize),
    /// Next cell we're moving toward.
    pub next_cell: (usize, usize),
    /// Interpolation progress 0..1 between current and next.
    pub progress: f32,
    /// Movement speed in cells per second.
    pub speed: f32,
    /// Current facing direction (smoothed yaw in radians).
    pub yaw: f32,
    /// Target yaw.
    target_yaw: f32,
}

impl AutoNavigator {
    pub fn new(maze: &MazeGrid, start: (usize, usize)) -> Self {
        let target = Self::find_farthest_dead_end(maze, start);
        let path = Self::find_path(maze, start, target);

        eprintln!("Navigator: start={:?} target={:?} path_len={}", start, target, path.len());
        if path.len() > 1 {
            // Print first 20 steps to show turns
            for (i, cell) in path.iter().take(20).enumerate() {
                let dir = if i > 0 {
                    let prev = path[i - 1];
                    let dx = cell.0 as i32 - prev.0 as i32;
                    let dy = cell.1 as i32 - prev.1 as i32;
                    match (dx, dy) {
                        (1, 0) => "E",
                        (-1, 0) => "W",
                        (0, 1) => "S",
                        (0, -1) => "N",
                        _ => "?",
                    }
                } else {
                    "*"
                };
                eprint!("({},{}):{} ", cell.0, cell.1, dir);
            }
            eprintln!("...");
        }

        let next = if path.len() > 1 {
            path[1]
        } else {
            start
        };

        let mut nav = Self {
            path: path.into(),
            current_cell: start,
            next_cell: next,
            progress: 0.0,
            speed: 1.8,
            yaw: 0.0,
            target_yaw: 0.0,
        };
        nav.update_target_yaw();
        nav.yaw = nav.target_yaw; // Snap initially
        nav
    }

    /// BFS to find the farthest reachable dead end from `start`.
    fn find_farthest_dead_end(maze: &MazeGrid, start: (usize, usize)) -> (usize, usize) {
        let mut visited = vec![false; maze.width * maze.height];
        let mut queue = VecDeque::new();
        let mut farthest = start;

        visited[start.1 * maze.width + start.0] = true;
        queue.push_back(start);

        while let Some((x, y)) = queue.pop_front() {
            // BFS ensures last popped = farthest; prefer dead ends
            farthest = (x, y);

            for (nx, ny) in maze.passage_neighbors(x, y) {
                let idx = ny * maze.width + nx;
                if !visited[idx] {
                    visited[idx] = true;
                    queue.push_back((nx, ny));
                }
            }
        }

        farthest
    }

    /// BFS shortest path from `start` to `goal`.
    fn find_path(
        maze: &MazeGrid,
        start: (usize, usize),
        goal: (usize, usize),
    ) -> Vec<(usize, usize)> {
        let mut visited = vec![false; maze.width * maze.height];
        let mut parent: Vec<Option<(usize, usize)>> = vec![None; maze.width * maze.height];
        let mut queue = VecDeque::new();

        visited[start.1 * maze.width + start.0] = true;
        queue.push_back(start);

        while let Some((x, y)) = queue.pop_front() {
            if (x, y) == goal {
                break;
            }
            for (nx, ny) in maze.passage_neighbors(x, y) {
                let idx = ny * maze.width + nx;
                if !visited[idx] {
                    visited[idx] = true;
                    parent[idx] = Some((x, y));
                    queue.push_back((nx, ny));
                }
            }
        }

        // Reconstruct path
        let mut path = Vec::new();
        let mut current = goal;
        loop {
            path.push(current);
            if current == start {
                break;
            }
            let idx = current.1 * maze.width + current.0;
            match parent[idx] {
                Some(p) => current = p,
                None => break, // unreachable if maze is connected
            }
        }
        path.reverse();
        path
    }

    fn update_target_yaw(&mut self) {
        let dx = self.next_cell.0 as f32 - self.current_cell.0 as f32;
        let dz = self.next_cell.1 as f32 - self.current_cell.1 as f32;
        if dx != 0.0 || dz != 0.0 {
            self.target_yaw = dz.atan2(dx);
        }
    }

    pub fn update(&mut self, dt: f32, maze: &MazeGrid) {
        self.progress += self.speed * dt;

        while self.progress >= 1.0 {
            self.progress -= 1.0;
            self.current_cell = self.next_cell;

            // Pop from path
            if !self.path.is_empty() {
                self.path.pop_front();
            }

            // If path exhausted, find new target
            if self.path.len() <= 1 {
                let target = Self::find_farthest_dead_end(maze, self.current_cell);
                self.path = Self::find_path(maze, self.current_cell, target).into();
            }

            self.next_cell = if self.path.len() > 1 {
                self.path[1]
            } else {
                self.current_cell
            };
            self.update_target_yaw();
        }

        // Smooth yaw interpolation (handle wraparound)
        let mut diff = self.target_yaw - self.yaw;
        if diff > std::f32::consts::PI {
            diff -= 2.0 * std::f32::consts::PI;
        }
        if diff < -std::f32::consts::PI {
            diff += 2.0 * std::f32::consts::PI;
        }
        self.yaw += diff * (1.0 - 0.05f32.powf(dt * 60.0));
    }

    pub fn world_position(&self) -> Vec3 {
        let from = grid_to_world(self.current_cell.0, self.current_cell.1);
        let to = grid_to_world(self.next_cell.0, self.next_cell.1);
        from.lerp(to, self.progress)
    }

    pub fn forward_direction(&self) -> Vec3 {
        vec3(self.yaw.cos(), 0.0, self.yaw.sin())
    }
}
