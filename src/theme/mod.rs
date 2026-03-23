pub mod christmas;
pub mod halloween;
pub mod stone;

use macroquad::prelude::*;

use crate::maze::grid::MazeGrid;
use crate::maze::navigator::CELL_SIZE;
use crate::renderer::billboard::BillboardSprite;
use crate::renderer::particles::ParticleConfig;

/// Defines all theme-specific visual parameters.
pub struct ThemeData {
    pub name: &'static str,

    // Textures
    pub wall_texture: Texture2D,
    pub floor_texture: Texture2D,
    pub ceiling_texture: Texture2D,
    pub wall_normal: Texture2D,
    pub flat_normal: Texture2D,

    // Lighting
    pub light_color: Vec3,
    pub light_radius: f32,
    pub ambient_boost: Vec3,

    // Fog
    pub fog_color_override: Option<Vec3>,
    pub fog_density_mult: f32,

    // Post-processing tweaks
    pub bloom_intensity: f32,
    pub bloom_threshold: f32,
    pub chromatic_amount: f32,
    pub vignette_strength: f32,

    // Torch flame color tint
    pub torch_tint: Color,

    // Billboard sprites for this theme
    pub billboard_texture: Texture2D,
    pub billboard_size: Vec2,
    pub billboard_tint: Color,

    // Jump scare sprite
    pub scare_texture: Texture2D,
    pub scare_size: Vec2,

    // Particle configs
    pub torch_particles: ParticleConfig,
    pub ambient_particles: ParticleConfig,
}

impl ThemeData {
    /// Place billboard sprites at maze dead ends according to theme.
    pub fn place_billboards(&self, maze: &MazeGrid, frequency: usize) -> Vec<BillboardSprite> {
        let dead_ends = maze.dead_ends();
        dead_ends
            .iter()
            .enumerate()
            .filter(|(i, _)| i % frequency == 0)
            .map(|(_, &(x, y))| BillboardSprite {
                position: vec3(x as f32 * CELL_SIZE, 0.0, y as f32 * CELL_SIZE),
                size: self.billboard_size,
                texture: self.billboard_texture.clone(),
                tint: self.billboard_tint,
            })
            .collect()
    }
}

pub struct ThemeManager {
    pub themes: Vec<ThemeData>,
    pub current_index: usize,
    pub transition_timer: f32,
    pub auto_cycle_interval: f32, // seconds between auto theme changes, 0 = disabled
}

impl ThemeManager {
    pub fn new(themes: Vec<ThemeData>, auto_cycle: f32) -> Self {
        Self {
            themes,
            current_index: 0,
            transition_timer: 0.0,
            auto_cycle_interval: auto_cycle,
        }
    }

    pub fn current(&self) -> &ThemeData {
        &self.themes[self.current_index]
    }

    pub fn next_theme(&mut self) {
        self.current_index = (self.current_index + 1) % self.themes.len();
        self.transition_timer = 0.0;
    }

    pub fn update(&mut self, dt: f32) {
        if self.auto_cycle_interval > 0.0 {
            self.transition_timer += dt;
            if self.transition_timer >= self.auto_cycle_interval {
                self.next_theme();
            }
        }
    }
}
