use macroquad::prelude::*;

use crate::procgen::{sprites, textures};
use crate::renderer::particles::ParticleConfig;
use super::ThemeData;

pub fn create() -> ThemeData {
    let wall_tex = Texture2D::from_image(&textures::generate_brick_texture());
    wall_tex.set_filter(FilterMode::Linear);
    let floor_tex = Texture2D::from_image(&textures::generate_floor_texture());
    floor_tex.set_filter(FilterMode::Linear);
    let ceiling_tex = Texture2D::from_image(&textures::generate_ceiling_texture());
    ceiling_tex.set_filter(FilterMode::Linear);
    let wall_normal = Texture2D::from_image(&textures::generate_brick_normal_map());
    wall_normal.set_filter(FilterMode::Linear);
    let flat_normal = Texture2D::from_image(&textures::generate_flat_normal_map());
    flat_normal.set_filter(FilterMode::Linear);

    let skeleton_tex = Texture2D::from_image(&sprites::generate_skeleton_sprite());
    skeleton_tex.set_filter(FilterMode::Nearest);

    ThemeData {
        name: "Stone Dungeon",
        wall_texture: wall_tex,
        floor_texture: floor_tex,
        ceiling_texture: ceiling_tex,
        wall_normal,
        flat_normal,
        light_color: vec3(1.0, 0.7, 0.3),
        light_radius: 12.0,
        ambient_boost: vec3(0.0, 0.0, 0.0),
        fog_color_override: None,
        fog_density_mult: 1.0,
        bloom_intensity: 0.8,
        bloom_threshold: 0.25,
        chromatic_amount: 0.3,
        vignette_strength: 1.8,
        torch_tint: Color::from_rgba(255, 180, 80, 255), // Warm orange flame
        billboard_texture: skeleton_tex.clone(),
        billboard_size: vec2(1.0, 1.5),
        billboard_tint: WHITE,
        scare_texture: skeleton_tex,
        scare_size: vec2(2.0, 3.0),
        torch_particles: ParticleConfig {
            max_particles: 30,
            spawn_rate: 5.0,
            life_range: (0.5, 1.5),
            speed_range: (0.2, 0.8),
            size_range: (0.03, 0.08),
            direction: Vec3::Y,
            spread: 0.3,
            gravity: vec3(0.0, 0.3, 0.0),
            color_start: Color::from_rgba(255, 200, 50, 220),
            color_end: Color::from_rgba(255, 50, 10, 0),
        },
        ambient_particles: ParticleConfig {
            max_particles: 20,
            spawn_rate: 3.0,
            life_range: (2.0, 5.0),
            speed_range: (0.05, 0.15),
            size_range: (0.01, 0.04),
            direction: Vec3::Y,
            spread: 1.0,
            gravity: vec3(0.0, 0.02, 0.0),
            color_start: Color::from_rgba(200, 190, 170, 80),
            color_end: Color::from_rgba(200, 190, 170, 0),
        },
    }
}
