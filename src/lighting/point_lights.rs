use macroquad::prelude::*;

use crate::maze::grid::MazeGrid;
use crate::maze::navigator::CELL_SIZE;

pub const MAX_SHADER_LIGHTS: usize = 8;

#[derive(Clone)]
pub struct PointLight {
    pub position: Vec3,
    pub color: Vec3,
    pub intensity: f32,
    pub radius: f32,
    pub flicker_phase: f32,
    pub flicker_speed: f32,
}

pub struct LightingState {
    pub all_lights: Vec<PointLight>,
    /// The nearest MAX_SHADER_LIGHTS lights to the camera, updated each frame.
    pub active_lights: Vec<PointLight>,
}

impl LightingState {
    /// Place lights at intersections and some corridor midpoints.
    pub fn from_maze(maze: &MazeGrid, light_color: Vec3, light_radius: f32) -> Self {
        let mut lights = Vec::new();
        let mut phase = 0.0f32;

        for y in 0..maze.height {
            for x in 0..maze.width {
                if !maze.is_passage(x, y) {
                    continue;
                }

                let neighbor_count = maze.passage_neighbor_count(x, y);

                // Place at intersections, dead ends, and every ~6th corridor cell
                // Only place at odd grid coords (logical passage cells, not carved walls)
                let is_logical = x % 2 == 1 && y % 2 == 1;
                let place = is_logical
                    && (neighbor_count >= 3
                        || neighbor_count == 1
                        || (x + y * 7) % 6 == 0);
                if place {
                    // Position light near wall (offset toward a wall neighbor for wall-mount effect)
                    let wall_offset = if !maze.is_passage(x + 1, y) {
                        vec3(0.7, 0.0, 0.0)
                    } else if !maze.is_passage(x, y + 1) {
                        vec3(0.0, 0.0, 0.7)
                    } else if x >= 1 && !maze.is_passage(x - 1, y) {
                        vec3(-0.7, 0.0, 0.0)
                    } else if y >= 1 && !maze.is_passage(x, y - 1) {
                        vec3(0.0, 0.0, -0.7)
                    } else {
                        Vec3::ZERO
                    };
                    lights.push(PointLight {
                        position: vec3(x as f32 * CELL_SIZE, 1.6, y as f32 * CELL_SIZE) + wall_offset,
                        color: light_color,
                        intensity: 1.0,
                        radius: light_radius,
                        flicker_phase: phase,
                        flicker_speed: 3.0 + phase.sin() * 2.0,
                    });
                    phase += 1.7; // offset each light's flicker
                }
            }
        }

        Self {
            all_lights: lights,
            active_lights: Vec::new(),
        }
    }

    /// Select the nearest lights to the camera.
    pub fn update(&mut self, camera_pos: Vec3, time: f32) {
        // Update flicker
        for light in &mut self.all_lights {
            let flicker = 0.85
                + 0.1 * (time * light.flicker_speed + light.flicker_phase).sin()
                + 0.05 * (time * light.flicker_speed * 2.3 + light.flicker_phase * 1.7).sin();
            light.intensity = flicker;
        }

        // Sort by distance to camera and take nearest
        let mut with_dist: Vec<(f32, usize)> = self
            .all_lights
            .iter()
            .enumerate()
            .map(|(i, l)| ((l.position - camera_pos).length_squared(), i))
            .collect();

        with_dist.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());

        self.active_lights = with_dist
            .iter()
            .take(MAX_SHADER_LIGHTS)
            .map(|(_, i)| self.all_lights[*i].clone())
            .collect();

        // Pad to MAX_SHADER_LIGHTS with dummy lights
        while self.active_lights.len() < MAX_SHADER_LIGHTS {
            self.active_lights.push(PointLight {
                position: vec3(0.0, -100.0, 0.0),
                color: Vec3::ZERO,
                intensity: 0.0,
                radius: 0.001,
                flicker_phase: 0.0,
                flicker_speed: 0.0,
            });
        }
    }

    /// Upload light data to a material as uniforms.
    pub fn upload_to_material(&self, mat: &Material, ambient: Vec3, fog_color: Vec3, fog_density: f32, camera_pos: Vec3, parallax_enabled: bool) {
        // Pack light positions as 8 individual vec3 uniforms
        for (i, light) in self.active_lights.iter().enumerate() {
            mat.set_uniform(&format!("light_pos_{}", i), light.position);
            mat.set_uniform(
                &format!("light_color_{}", i),
                light.color * light.intensity,
            );
            mat.set_uniform(&format!("light_radius_{}", i), light.radius);
        }

        mat.set_uniform("ambient_color", ambient);
        mat.set_uniform("fog_color", fog_color);
        mat.set_uniform("fog_density", fog_density);
        mat.set_uniform("camera_pos", camera_pos);
        mat.set_uniform("parallax_enabled", if parallax_enabled { 1.0f32 } else { 0.0f32 });
    }
}
