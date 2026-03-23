use macroquad::prelude::*;

/// Generate a soft circle particle texture (64x64).
pub fn generate_particle_texture() -> Image {
    let size: u16 = 64;
    let mut image = Image::gen_image_color(size, size, Color::from_rgba(0, 0, 0, 0));
    let center = size as f32 / 2.0;
    let radius = center - 1.0;

    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let dist = (dx * dx + dy * dy).sqrt();
            let alpha = (1.0 - (dist / radius).clamp(0.0, 1.0)).powi(2);
            image.set_pixel(
                x as u32,
                y as u32,
                Color::from_rgba(255, 255, 255, (alpha * 255.0) as u8),
            );
        }
    }

    image
}

/// Generate a torch flame sprite (32x64).
pub fn generate_torch_sprite() -> Image {
    let w: u16 = 32;
    let h: u16 = 64;
    let mut image = Image::gen_image_color(w, h, Color::from_rgba(0, 0, 0, 0));

    // Image layout top-to-bottom: narrow flame tip → wide flame base → bracket
    // UV y=0 maps to billboard top, y=1 maps to billboard bottom
    // So top of image = top of billboard = flame tip (narrow)
    //    bottom of image = bottom of billboard = bracket (wall mount)

    let bracket_start = 48; // bottom 16 pixels are the bracket

    for y in 0..h {
        for x in 0..w {
            let nx = (x as f32 / w as f32) * 2.0 - 1.0;

            if (y as u32) >= bracket_start {
                // Torch bracket / sconce
                let by = (y as u32 - bracket_start) as f32 / (h as u32 - bracket_start) as f32;
                let bracket_width = 0.25 + by * 0.15;
                if nx.abs() < bracket_width {
                    let v = (80.0 - by * 30.0) as u8;
                    image.set_pixel(x as u32, y as u32, Color::from_rgba(v, (v as f32 * 0.7) as u8, (v as f32 * 0.4) as u8, 255));
                }
            } else {
                // Flame region: ny goes 0 (top = narrow tip) to 1 (bottom = wide base)
                let ny = y as f32 / bracket_start as f32;

                // Wide at base (ny=1), narrow at tip (ny=0)
                let width = ny * 0.7 + 0.05;
                let in_flame = nx.abs() < width;

                if in_flame {
                    let center_dist = nx.abs() / width;
                    let intensity = ny * (1.0 - center_dist * center_dist);

                    // Hot white-yellow core, orange-red edges
                    let core = (1.0 - center_dist).max(0.0);
                    let r = (255.0 * intensity.min(1.0)) as u8;
                    let g = ((150.0 + 105.0 * core) * intensity) as u8;
                    let b = ((30.0 + 120.0 * core * core) * intensity) as u8;
                    let a = (255.0 * (intensity * 1.5).clamp(0.0, 1.0)) as u8;
                    image.set_pixel(x as u32, y as u32, Color::from_rgba(r, g, b, a));
                }
            }
        }
    }

    image
}

/// Generate a skeleton/monster sprite (32x48) for jump scares.
pub fn generate_skeleton_sprite() -> Image {
    let w: u16 = 32;
    let h: u16 = 48;
    let mut image = Image::gen_image_color(w, h, Color::from_rgba(0, 0, 0, 0));

    let bone = Color::from_rgba(220, 210, 190, 255);
    let eye = Color::from_rgba(200, 30, 30, 255);

    // Head (circle at top)
    let head_cx = 16.0;
    let head_cy = 10.0;
    let head_r = 8.0;
    for y in 0..h {
        for x in 0..w {
            let dx = x as f32 - head_cx;
            let dy = y as f32 - head_cy;
            let dist = (dx * dx + dy * dy).sqrt();

            if dist < head_r {
                image.set_pixel(x as u32, y as u32, bone);
            }
        }
    }

    // Eyes
    for ey in 6..10 {
        for ex in [12, 13, 19, 20] {
            image.set_pixel(ex, ey, eye);
        }
    }

    // Mouth
    for mx in 12..21 {
        image.set_pixel(mx, 14, Color::from_rgba(40, 20, 20, 255));
        if mx % 2 == 0 {
            image.set_pixel(mx, 13, bone);
        }
    }

    // Spine and ribs
    for sy in 19..40 {
        image.set_pixel(15, sy as u32, bone);
        image.set_pixel(16, sy as u32, bone);

        // Ribs every 4 pixels
        if sy % 4 == 0 && sy < 36 {
            for rx in 10..22 {
                image.set_pixel(rx, sy as u32, bone);
            }
        }
    }

    // Arms
    for i in 0..8 {
        image.set_pixel(15 - i, (22 + i) as u32, bone);
        image.set_pixel(16 + i, (22 + i) as u32, bone);
    }

    // Legs
    for i in 0..8 {
        image.set_pixel((13 - i / 2) as u32, (40 + i) as u32, bone);
        image.set_pixel((18 + i / 2) as u32, (40 + i) as u32, bone);
    }

    image
}

/// Generate a ghost sprite (32x48).
pub fn generate_ghost_sprite() -> Image {
    let w: u16 = 32;
    let h: u16 = 48;
    let mut image = Image::gen_image_color(w, h, Color::from_rgba(0, 0, 0, 0));

    let cx = 16.0f32;

    for y in 0..h {
        for x in 0..w {
            let ny = y as f32 / h as f32;
            let dx = x as f32 - cx;

            // Ghost body: elliptical top, wavy bottom
            let width = if ny < 0.6 {
                12.0 * (1.0 - (ny - 0.3).powi(2) / 0.09).max(0.0).sqrt()
            } else {
                12.0 - (ny - 0.6) * 5.0
            };

            let wave = if ny > 0.7 {
                (x as f32 * 0.8).sin() * 3.0 * (ny - 0.7) / 0.3
            } else {
                0.0
            };

            if dx.abs() < width + wave && ny < 0.95 {
                let alpha = if ny > 0.8 {
                    ((0.95 - ny) / 0.15).clamp(0.0, 1.0)
                } else {
                    0.7
                };
                image.set_pixel(
                    x as u32,
                    y as u32,
                    Color::from_rgba(230, 240, 255, (alpha * 255.0) as u8),
                );
            }
        }
    }

    // Eyes
    for ey in 14..20 {
        for ex in [11, 12, 13, 19, 20, 21] {
            image.set_pixel(ex, ey, Color::from_rgba(20, 20, 60, 230));
        }
    }

    // Mouth
    for mx in 13..20 {
        image.set_pixel(mx, 24, Color::from_rgba(20, 20, 60, 200));
        image.set_pixel(mx, 25, Color::from_rgba(20, 20, 60, 200));
    }

    image
}

/// Generate a Santa Claus sprite (32x48).
pub fn generate_santa_sprite() -> Image {
    let w: u16 = 32;
    let h: u16 = 48;
    let mut image = Image::gen_image_color(w, h, Color::from_rgba(0, 0, 0, 0));

    let red = Color::from_rgba(200, 30, 30, 255);
    let white = Color::from_rgba(240, 240, 240, 255);
    let skin = Color::from_rgba(230, 190, 160, 255);
    let black = Color::from_rgba(30, 30, 30, 255);
    let belt = Color::from_rgba(80, 60, 20, 255);

    for y in 0..h {
        for x in 0..w {
            let cx = 16.0f32;
            let dx = x as f32 - cx;
            let ny = y as f32;

            // Hat (triangle)
            if ny < 12.0 {
                let hat_width = (ny / 12.0) * 10.0;
                if dx.abs() < hat_width {
                    image.set_pixel(x as u32, y as u32, red);
                }
            }

            // Hat brim
            if ny >= 12.0 && ny < 14.0 && dx.abs() < 12.0 {
                image.set_pixel(x as u32, y as u32, white);
            }

            // Face
            if ny >= 14.0 && ny < 22.0 && dx.abs() < 8.0 {
                image.set_pixel(x as u32, y as u32, skin);
            }

            // Eyes
            if ny >= 16.0 && ny < 18.0 && (dx.abs() > 2.0 && dx.abs() < 5.0) {
                image.set_pixel(x as u32, y as u32, black);
            }

            // Beard
            if ny >= 20.0 && ny < 28.0 && dx.abs() < 10.0 - (ny - 20.0) * 0.5 {
                image.set_pixel(x as u32, y as u32, white);
            }

            // Body
            if ny >= 24.0 && ny < 40.0 && dx.abs() < 12.0 {
                image.set_pixel(x as u32, y as u32, red);
            }

            // Belt
            if ny >= 32.0 && ny < 35.0 && dx.abs() < 12.0 {
                image.set_pixel(x as u32, y as u32, belt);
            }
            // Belt buckle
            if ny >= 32.0 && ny < 35.0 && dx.abs() < 3.0 {
                image.set_pixel(x as u32, y as u32, Color::from_rgba(200, 180, 50, 255));
            }

            // White trim
            if ny >= 38.0 && ny < 40.0 && dx.abs() < 12.0 {
                image.set_pixel(x as u32, y as u32, white);
            }

            // Boots
            if ny >= 40.0 && ny < 47.0 {
                if (dx > -10.0 && dx < -2.0) || (dx > 2.0 && dx < 10.0) {
                    image.set_pixel(x as u32, y as u32, black);
                }
            }

            // Pompom on hat
            if ny < 4.0 && dx.abs() < 3.0 {
                image.set_pixel(x as u32, y as u32, white);
            }
        }
    }

    image
}

/// Generate a jack-o-lantern sprite (32x32).
pub fn generate_jackolantern_sprite() -> Image {
    let size: u16 = 32;
    let mut image = Image::gen_image_color(size, size, Color::from_rgba(0, 0, 0, 0));

    let orange = Color::from_rgba(230, 140, 20, 255);
    let dark_orange = Color::from_rgba(180, 100, 10, 255);
    let glow = Color::from_rgba(255, 220, 50, 255);
    let stem = Color::from_rgba(60, 100, 30, 255);

    let cx = 16.0f32;
    let cy = 18.0f32;
    let rx = 14.0f32;
    let ry = 12.0f32;

    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;

            // Pumpkin body (ellipse)
            let inside = (dx / rx).powi(2) + (dy / ry).powi(2) < 1.0;

            if inside {
                // Vertical ridges
                let ridge = ((dx * 0.5).sin().abs() * 0.3).clamp(0.0, 1.0);
                let col = if ridge > 0.2 { dark_orange } else { orange };

                // Face cutouts
                let is_eye_l = dx > -9.0 && dx < -4.0 && dy > -5.0 && dy < 0.0;
                let is_eye_r = dx > 4.0 && dx < 9.0 && dy > -5.0 && dy < 0.0;
                let is_mouth = dy > 2.0 && dy < 7.0 && dx.abs() < 8.0 && ((dx + dy * 0.3).abs() % 4.0 > 1.5 || dy > 5.0);

                if is_eye_l || is_eye_r || is_mouth {
                    image.set_pixel(x as u32, y as u32, glow);
                } else {
                    image.set_pixel(x as u32, y as u32, col);
                }
            }

            // Stem
            if dx.abs() < 2.0 && y < 8 && y > 4 {
                image.set_pixel(x as u32, y as u32, stem);
            }
        }
    }

    image
}

/// Generate a present/gift box sprite (24x24).
pub fn generate_present_sprite() -> Image {
    let size: u16 = 24;
    let mut image = Image::gen_image_color(size, size, Color::from_rgba(0, 0, 0, 0));

    let body = Color::from_rgba(200, 40, 40, 255);
    let ribbon = Color::from_rgba(255, 220, 50, 255);

    for y in 4..22 {
        for x in 2..22 {
            // Box body
            image.set_pixel(x as u32, y as u32, body);

            // Ribbon cross
            if (x > 10 && x < 14) || (y > 11 && y < 15) {
                image.set_pixel(x as u32, y as u32, ribbon);
            }
        }
    }

    // Bow on top
    for y in 1..6 {
        for x in 7..17 {
            let dx = x as f32 - 12.0;
            let dy = y as f32 - 3.0;
            if (dx.abs() + dy.abs()) < 5.0 {
                image.set_pixel(x as u32, y as u32, ribbon);
            }
        }
    }

    image
}
