use macroquad::prelude::*;

use crate::procgen::sprites;
use crate::procgen::textures as base_tex;
use crate::procgen::noise::{fbm, value_noise};
use crate::renderer::particles::ParticleConfig;
use super::ThemeData;

fn generate_candy_cane_wall() -> Image {
    let size = 256u32;
    let mut image = Image::gen_image_color(256, 256, Color::from_rgba(240, 240, 240, 255));

    for py in 0..size {
        for px in 0..size {
            // Diagonal stripes
            let stripe = ((px as f32 + py as f32) * 0.08).sin();
            let noise = value_noise(px as f32 * 0.1, py as f32 * 0.1) * 0.1;

            if stripe + noise > 0.0 {
                // Red stripe
                let r = (220.0 + noise * 30.0).clamp(0.0, 255.0) as u8;
                let g = (40.0 + noise * 20.0).clamp(0.0, 255.0) as u8;
                let b = (40.0 + noise * 20.0).clamp(0.0, 255.0) as u8;
                image.set_pixel(px, py, Color::from_rgba(r, g, b, 255));
            } else {
                // White stripe with slight variation
                let base = 235.0 + noise * 20.0;
                let v = base.clamp(0.0, 255.0) as u8;
                image.set_pixel(px, py, Color::from_rgba(v, v, v, 255));
            }
        }
    }
    image
}

fn generate_snowy_floor() -> Image {
    let size = 256u32;
    let mut image = Image::gen_image_color(256, 256, Color::from_rgba(200, 210, 220, 255));

    for py in 0..size {
        for px in 0..size {
            let noise = fbm(px as f32 * 0.03, py as f32 * 0.03, 5);
            // Snowy stone: mostly white with gray stone showing through
            let snow_depth = value_noise(px as f32 * 0.02, py as f32 * 0.02);

            if snow_depth > 0.4 {
                // Snow
                let v = (210.0 + noise * 30.0).clamp(0.0, 255.0);
                image.set_pixel(px, py, Color::from_rgba(v as u8, (v * 1.02) as u8, (v * 1.05).min(255.0) as u8, 255));
            } else {
                // Stone showing through
                let base = 100.0 + noise * 40.0;
                let v = base.clamp(0.0, 255.0) as u8;
                image.set_pixel(px, py, Color::from_rgba(v, v, (v as f32 * 1.05).min(255.0) as u8, 255));
            }
        }
    }
    image
}

fn generate_wooden_ceiling() -> Image {
    let size = 256u32;
    let mut image = Image::gen_image_color(256, 256, Color::from_rgba(80, 55, 35, 255));

    for py in 0..size {
        for px in 0..size {
            // Wood grain: horizontal lines with variation
            let grain = (py as f32 * 0.5 + value_noise(px as f32 * 0.02, py as f32 * 0.5) * 10.0).sin() * 0.5 + 0.5;
            let noise = fbm(px as f32 * 0.05, py as f32 * 0.05, 3);

            // Plank boundaries
            let plank = (px as f32 / 64.0).floor();
            let plank_edge = (px as f32 % 64.0) < 1.5;

            let base = 70.0 + grain * 25.0 + noise * 15.0;
            if plank_edge {
                let v = (base * 0.5) as u8;
                image.set_pixel(px, py, Color::from_rgba(v, (v as f32 * 0.7) as u8, (v as f32 * 0.5) as u8, 255));
            } else {
                let variation = value_noise(plank, 0.0) * 20.0 - 10.0;
                let r = (base + variation).clamp(0.0, 255.0) as u8;
                let g = ((base + variation) * 0.7).clamp(0.0, 255.0) as u8;
                let b = ((base + variation) * 0.45).clamp(0.0, 255.0) as u8;
                image.set_pixel(px, py, Color::from_rgba(r, g, b, 255));
            }
        }
    }
    image
}

pub fn create() -> ThemeData {
    let wall_tex = Texture2D::from_image(&generate_candy_cane_wall());
    wall_tex.set_filter(FilterMode::Linear);
    let floor_tex = Texture2D::from_image(&generate_snowy_floor());
    floor_tex.set_filter(FilterMode::Linear);
    let ceiling_tex = Texture2D::from_image(&generate_wooden_ceiling());
    ceiling_tex.set_filter(FilterMode::Linear);
    // Reuse normal maps (candy cane is smooth, so flat normal is fine)
    let wall_normal = Texture2D::from_image(&base_tex::generate_flat_normal_map());
    wall_normal.set_filter(FilterMode::Linear);
    let flat_normal = Texture2D::from_image(&base_tex::generate_flat_normal_map());
    flat_normal.set_filter(FilterMode::Linear);

    let santa_tex = Texture2D::from_image(&sprites::generate_santa_sprite());
    santa_tex.set_filter(FilterMode::Nearest);
    let present_tex = Texture2D::from_image(&sprites::generate_present_sprite());
    present_tex.set_filter(FilterMode::Nearest);

    ThemeData {
        name: "Christmas",
        wall_texture: wall_tex,
        floor_texture: floor_tex,
        ceiling_texture: ceiling_tex,
        wall_normal,
        flat_normal,
        light_color: vec3(1.0, 0.9, 0.6),  // Warm golden
        light_radius: 14.0,
        ambient_boost: vec3(0.05, 0.04, 0.02),
        fog_color_override: Some(vec3(0.06, 0.07, 0.12)),
        fog_density_mult: 0.7,
        bloom_intensity: 1.0,
        bloom_threshold: 0.2,
        chromatic_amount: 0.15,
        vignette_strength: 1.2,
        torch_tint: Color::from_rgba(255, 220, 120, 255), // Warm golden flame
        billboard_texture: present_tex,
        billboard_size: vec2(0.6, 0.6),
        billboard_tint: WHITE,
        scare_texture: santa_tex,
        scare_size: vec2(2.0, 3.0),
        torch_particles: ParticleConfig {
            max_particles: 20,
            spawn_rate: 4.0,
            life_range: (0.8, 2.0),
            speed_range: (0.1, 0.4),
            size_range: (0.02, 0.05),
            direction: Vec3::Y,
            spread: 0.2,
            gravity: vec3(0.0, 0.2, 0.0),
            color_start: Color::from_rgba(255, 230, 150, 200),
            color_end: Color::from_rgba(255, 180, 80, 0),
        },
        ambient_particles: ParticleConfig {
            max_particles: 60,
            spawn_rate: 12.0,
            life_range: (3.0, 7.0),
            speed_range: (0.1, 0.3),
            size_range: (0.01, 0.04),
            direction: vec3(0.0, -1.0, 0.0), // Snow falling down
            spread: 1.5,
            gravity: vec3(0.0, -0.05, 0.0),
            color_start: Color::from_rgba(240, 245, 255, 180),
            color_end: Color::from_rgba(220, 230, 255, 0),
        },
    }
}
