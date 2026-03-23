use macroquad::prelude::*;

use super::noise::{fbm, hash_int2, value_noise};

const TEX_SIZE: u16 = 256;

fn new_image(color: Color) -> Image {
    Image::gen_image_color(TEX_SIZE, TEX_SIZE, color)
}

/// Generate a brick wall diffuse texture.
pub fn generate_brick_texture() -> Image {
    let size = TEX_SIZE as u32;
    let mut image = new_image(Color::from_rgba(120, 100, 85, 255));

    let brick_rows = 8;
    let brick_cols = 4;
    let brick_h = size / brick_rows;
    let brick_w = size / brick_cols;
    let mortar = 3u32; // mortar width in pixels

    for py in 0..size {
        for px in 0..size {
            let row = py / brick_h;
            let offset = if row % 2 == 1 { brick_w / 2 } else { 0 };
            let col = ((px + offset) % size) / brick_w;
            let local_x = (px + offset) % brick_w;
            let local_y = py % brick_h;

            let is_mortar = local_x < mortar || local_y < mortar;

            if is_mortar {
                // Dark mortar
                let n = fbm(px as f32 * 0.1, py as f32 * 0.1, 3);
                let base = 40.0 + n * 20.0;
                image.set_pixel(px, py, Color::from_rgba(base as u8, (base * 0.9) as u8, (base * 0.8) as u8, 255));
            } else {
                // Brick face with per-brick color variation
                let variation = hash_int2(col as i32, row as i32);
                let noise = fbm(px as f32 * 0.05, py as f32 * 0.05, 4);

                let r = (140.0 + variation * 40.0 - 20.0 + noise * 30.0 - 15.0).clamp(0.0, 255.0);
                let g = (100.0 + variation * 20.0 - 10.0 + noise * 20.0 - 10.0).clamp(0.0, 255.0);
                let b = (80.0 + variation * 15.0 - 7.0 + noise * 15.0 - 7.0).clamp(0.0, 255.0);

                image.set_pixel(px, py, Color::from_rgba(r as u8, g as u8, b as u8, 255));
            }
        }
    }

    image
}

/// Generate a brick normal map (matching the brick texture layout).
pub fn generate_brick_normal_map() -> Image {
    let size = TEX_SIZE as u32;
    let mut image = new_image( Color::from_rgba(128, 128, 255, 255)); // flat normal

    let brick_rows = 8;
    let brick_cols = 4;
    let brick_h = size / brick_rows;
    let brick_w = size / brick_cols;
    let mortar = 3u32;
    let bevel = 4u32; // bevel zone near mortar

    for py in 0..size {
        for px in 0..size {
            let row = py / brick_h;
            let offset = if row % 2 == 1 { brick_w / 2 } else { 0 };
            let local_x = (px + offset) % brick_w;
            let local_y = py % brick_h;

            let is_mortar = local_x < mortar || local_y < mortar;

            if is_mortar {
                // Recessed mortar: normal points slightly inward, height = low
                image.set_pixel(px, py, Color::from_rgba(128, 128, 200, 30));
            } else {
                // Bevel near edges
                let dx = if local_x < mortar + bevel {
                    (local_x - mortar) as f32 / bevel as f32
                } else if local_x >= brick_w - bevel {
                    -((brick_w - local_x) as f32 / bevel as f32 - 1.0)
                } else {
                    0.0
                };

                let dy = if local_y < mortar + bevel {
                    (local_y - mortar) as f32 / bevel as f32
                } else if local_y >= brick_h - bevel {
                    -((brick_h - local_y) as f32 / bevel as f32 - 1.0)
                } else {
                    0.0
                };

                // Height: 1.0 on brick face, 0.0 at mortar edge, smooth bevel
                let bevel_x = if local_x < mortar + bevel {
                    (local_x - mortar) as f32 / bevel as f32
                } else if local_x >= brick_w - bevel {
                    (brick_w - local_x) as f32 / bevel as f32
                } else {
                    1.0
                };
                let bevel_y = if local_y < mortar + bevel {
                    (local_y - mortar) as f32 / bevel as f32
                } else if local_y >= brick_h - bevel {
                    (brick_h - local_y) as f32 / bevel as f32
                } else {
                    1.0
                };
                let height = (bevel_x.min(bevel_y)).clamp(0.0, 1.0);

                // Add surface noise
                let noise = value_noise(px as f32 * 0.3, py as f32 * 0.3) * 0.1 - 0.05;
                let height_noise = value_noise(px as f32 * 0.5 + 50.0, py as f32 * 0.5 + 50.0) * 0.1;
                let final_height = (height + height_noise).clamp(0.0, 1.0);

                let nx = (dx * 0.5 + noise).clamp(-1.0, 1.0);
                let ny = (dy * 0.5 + noise).clamp(-1.0, 1.0);
                let nz = (1.0 - nx * nx - ny * ny).max(0.0).sqrt();

                let r = ((nx * 0.5 + 0.5) * 255.0) as u8;
                let g = ((ny * 0.5 + 0.5) * 255.0) as u8;
                let b = ((nz * 0.5 + 0.5) * 255.0) as u8;
                let a = (final_height * 255.0) as u8;

                image.set_pixel(px, py, Color::from_rgba(r, g, b, a));
            }
        }
    }

    image
}

/// Generate a stone floor texture.
pub fn generate_floor_texture() -> Image {
    let size = TEX_SIZE as u32;
    let mut image = new_image( Color::from_rgba(80, 80, 85, 255));

    let tile_size = size / 4;
    let grout = 2u32;

    for py in 0..size {
        for px in 0..size {
            let tx = px % tile_size;
            let ty = py % tile_size;
            let tile_col = px / tile_size;
            let tile_row = py / tile_size;

            let is_grout = tx < grout || ty < grout;

            if is_grout {
                let n = value_noise(px as f32 * 0.2, py as f32 * 0.2);
                let v = (30.0 + n * 15.0) as u8;
                image.set_pixel(px, py, Color::from_rgba(v, v, (v as f32 * 1.05) as u8, 255));
            } else {
                let variation = hash_int2(tile_col as i32, tile_row as i32);
                let noise = fbm(px as f32 * 0.04, py as f32 * 0.04, 4);

                let base = 70.0 + variation * 30.0 + noise * 25.0;
                let r = (base * 0.95).clamp(0.0, 255.0) as u8;
                let g = (base * 0.95).clamp(0.0, 255.0) as u8;
                let b = (base * 1.0).clamp(0.0, 255.0) as u8;

                image.set_pixel(px, py, Color::from_rgba(r, g, b, 255));
            }
        }
    }

    image
}

/// Generate a dark ceiling texture.
pub fn generate_ceiling_texture() -> Image {
    let size = TEX_SIZE as u32;
    let mut image = new_image( Color::from_rgba(40, 38, 35, 255));

    for py in 0..size {
        for px in 0..size {
            let noise = fbm(px as f32 * 0.03, py as f32 * 0.03, 5);
            let base = 35.0 + noise * 20.0;
            let r = (base * 0.95).clamp(0.0, 255.0) as u8;
            let g = (base * 0.93).clamp(0.0, 255.0) as u8;
            let b = (base * 0.90).clamp(0.0, 255.0) as u8;
            image.set_pixel(px, py, Color::from_rgba(r, g, b, 255));
        }
    }

    image
}

/// Generate a simple flat normal map (for floor/ceiling).
pub fn generate_flat_normal_map() -> Image {
    let size = TEX_SIZE as u32;
    let mut image = new_image( Color::from_rgba(128, 128, 255, 255));

    for py in 0..size {
        for px in 0..size {
            let noise_x = value_noise(px as f32 * 0.2 + 100.0, py as f32 * 0.2) * 0.06 - 0.03;
            let noise_y = value_noise(px as f32 * 0.2, py as f32 * 0.2 + 100.0) * 0.06 - 0.03;
            let nz = (1.0 - noise_x * noise_x - noise_y * noise_y).max(0.0).sqrt();

            let r = ((noise_x * 0.5 + 0.5) * 255.0) as u8;
            let g = ((noise_y * 0.5 + 0.5) * 255.0) as u8;
            let b = ((nz * 0.5 + 0.5) * 255.0) as u8;
            image.set_pixel(px, py, Color::from_rgba(r, g, b, 255));
        }
    }

    image
}
