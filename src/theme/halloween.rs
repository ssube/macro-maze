use macroquad::prelude::*;

use crate::procgen::sprites;
use crate::procgen::textures as base_tex;
use crate::procgen::noise::{fbm, value_noise};
use crate::renderer::particles::ParticleConfig;
use super::ThemeData;

fn generate_halloween_wall() -> Image {
    let size = 256u32;
    let mut image = Image::gen_image_color(256, 256, Color::from_rgba(50, 45, 40, 255));

    let brick_rows = 8u32;
    let brick_cols = 4u32;
    let brick_h = size / brick_rows;
    let brick_w = size / brick_cols;
    let mortar = 3u32;

    for py in 0..size {
        for px in 0..size {
            let row = py / brick_h;
            let offset = if row % 2 == 1 { brick_w / 2 } else { 0 };
            let local_x = (px + offset) % brick_w;
            let local_y = py % brick_h;
            let is_mortar = local_x < mortar || local_y < mortar;

            if is_mortar {
                let n = fbm(px as f32 * 0.1, py as f32 * 0.1, 3);
                let base = 20.0 + n * 15.0;
                image.set_pixel(px, py, Color::from_rgba(
                    (base * 0.6) as u8,
                    (base * 0.8) as u8,
                    (base * 0.5) as u8,
                    255,
                ));
            } else {
                let noise = fbm(px as f32 * 0.05, py as f32 * 0.05, 4);
                // Dark stone with green moss patches
                let moss = value_noise(px as f32 * 0.02, py as f32 * 0.02);
                let moss_factor = if moss > 0.6 { (moss - 0.6) * 2.5 } else { 0.0 };

                let r = (50.0 + noise * 20.0 - moss_factor * 20.0).clamp(0.0, 255.0);
                let g = (45.0 + noise * 15.0 + moss_factor * 30.0).clamp(0.0, 255.0);
                let b = (40.0 + noise * 10.0 - moss_factor * 10.0).clamp(0.0, 255.0);

                image.set_pixel(px, py, Color::from_rgba(r as u8, g as u8, b as u8, 255));
            }
        }
    }
    image
}

fn generate_halloween_floor() -> Image {
    let size = 256u32;
    let mut image = Image::gen_image_color(256, 256, Color::from_rgba(35, 30, 28, 255));

    for py in 0..size {
        for px in 0..size {
            let noise = fbm(px as f32 * 0.04, py as f32 * 0.04, 4);
            let base = 30.0 + noise * 20.0;
            // Occasional reddish stain
            let stain = value_noise(px as f32 * 0.01 + 50.0, py as f32 * 0.01 + 50.0);
            let stain_f = if stain > 0.7 { (stain - 0.7) * 3.0 } else { 0.0 };

            let r = (base + stain_f * 30.0).clamp(0.0, 255.0) as u8;
            let g = (base * 0.8).clamp(0.0, 255.0) as u8;
            let b = (base * 0.7).clamp(0.0, 255.0) as u8;
            image.set_pixel(px, py, Color::from_rgba(r, g, b, 255));
        }
    }
    image
}

pub fn create() -> ThemeData {
    let wall_tex = Texture2D::from_image(&generate_halloween_wall());
    wall_tex.set_filter(FilterMode::Linear);
    let floor_tex = Texture2D::from_image(&generate_halloween_floor());
    floor_tex.set_filter(FilterMode::Linear);
    let ceiling_tex = Texture2D::from_image(&base_tex::generate_ceiling_texture());
    ceiling_tex.set_filter(FilterMode::Linear);
    let wall_normal = Texture2D::from_image(&base_tex::generate_brick_normal_map());
    wall_normal.set_filter(FilterMode::Linear);
    let flat_normal = Texture2D::from_image(&base_tex::generate_flat_normal_map());
    flat_normal.set_filter(FilterMode::Linear);

    let ghost_tex = Texture2D::from_image(&sprites::generate_ghost_sprite());
    ghost_tex.set_filter(FilterMode::Nearest);
    let jackolantern_tex = Texture2D::from_image(&sprites::generate_jackolantern_sprite());
    jackolantern_tex.set_filter(FilterMode::Nearest);

    ThemeData {
        name: "Halloween",
        wall_texture: wall_tex,
        floor_texture: floor_tex,
        ceiling_texture: ceiling_tex,
        wall_normal,
        flat_normal,
        light_color: vec3(0.4, 0.9, 0.3),  // Eerie green, brighter
        light_radius: 13.0,
        ambient_boost: vec3(0.06, 0.03, 0.08),
        fog_color_override: Some(vec3(0.04, 0.03, 0.06)),
        fog_density_mult: 1.0,
        bloom_intensity: 0.9,
        bloom_threshold: 0.2,
        chromatic_amount: 0.4,
        vignette_strength: 2.5,
        torch_tint: Color::from_rgba(80, 255, 80, 255), // Eerie green flame
        billboard_texture: jackolantern_tex,
        billboard_size: vec2(0.8, 0.8),
        billboard_tint: WHITE,
        scare_texture: ghost_tex,
        scare_size: vec2(2.5, 3.5),
        torch_particles: ParticleConfig {
            max_particles: 25,
            spawn_rate: 4.0,
            life_range: (0.8, 2.0),
            speed_range: (0.15, 0.5),
            size_range: (0.02, 0.08),
            direction: Vec3::Y,
            spread: 0.4,
            gravity: vec3(0.0, 0.2, 0.0),
            color_start: Color::from_rgba(50, 255, 50, 200),
            color_end: Color::from_rgba(100, 50, 200, 0),
        },
        ambient_particles: ParticleConfig {
            max_particles: 30,
            spawn_rate: 5.0,
            life_range: (3.0, 6.0),
            speed_range: (0.03, 0.1),
            size_range: (0.02, 0.05),
            direction: vec3(0.0, -0.3, 0.0), // Falling leaves
            spread: 0.8,
            gravity: vec3(0.0, -0.1, 0.0),
            color_start: Color::from_rgba(180, 100, 30, 120),
            color_end: Color::from_rgba(120, 60, 20, 0),
        },
    }
}
