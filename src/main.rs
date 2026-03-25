#![allow(dead_code)]

mod lighting;
mod maze;
mod procgen;
mod renderer;
mod theme;

use macroquad::prelude::*;

use lighting::point_lights::LightingState;
use lighting::time_of_day::TimeOfDay;
use maze::generator;
use maze::navigator::{AutoNavigator, CELL_SIZE};
use renderer::billboard::{BillboardRenderer, BillboardSprite};
use renderer::camera::FirstPersonCamera;
use renderer::geometry::{build_chunks, chunk_visible, MazeChunk};
use renderer::materials;
use renderer::particles::{ParticleEmitter, ParticleSystem};
use renderer::postprocess::PostProcessPipeline;
use theme::ThemeManager;

const LOGICAL_MAZE_W: usize = 40;
const LOGICAL_MAZE_H: usize = 40;

fn window_conf() -> Conf {
    Conf {
        window_title: "Macro Maze".to_string(),
        window_width: 1280,
        window_height: 720,
        window_resizable: true,
        ..Default::default()
    }
}

/// Rebuild all theme-dependent resources from the current theme.
fn apply_theme(
    theme_mgr: &ThemeManager,
    maze: &maze::grid::MazeGrid,
) -> (
    Vec<MazeChunk>,
    Material,
    Material,
    Material,
    LightingState,
    Vec<BillboardSprite>,
    Vec<ParticleEmitter>,
) {
    let td = theme_mgr.current();

    let chunks = build_chunks(
        maze,
        Some(td.wall_texture.clone()),
        Some(td.floor_texture.clone()),
        Some(td.ceiling_texture.clone()),
    );

    let wall_mat = materials::create_scene_material(td.wall_normal.clone())
        .expect("Failed to create wall material");
    let floor_mat = materials::create_scene_material(td.flat_normal.clone())
        .expect("Failed to create floor material");
    let ceiling_mat = materials::create_scene_material(td.flat_normal.clone())
        .expect("Failed to create ceiling material");

    let lighting = LightingState::from_maze(maze, td.light_color, td.light_radius);

    let mut billboards = td.place_billboards(maze, 5);

    // Add torch flame billboards at light positions
    // Billboard is bottom-anchored, so position is the base of the bracket
    let torch_tex = Texture2D::from_image(&crate::procgen::sprites::generate_torch_sprite());
    torch_tex.set_filter(FilterMode::Nearest);
    for light in &lighting.all_lights {
        // Place bracket base slightly below the light point
        // Light is at Y=1.6, torch billboard bottom at Y=1.15 (bracket), flame extends to ~1.75
        billboards.push(BillboardSprite {
            position: vec3(light.position.x, 0.7, light.position.z),
            size: vec2(0.25, 0.6),
            texture: torch_tex.clone(),
            tint: td.torch_tint,
        });
    }

    // Create particle emitters from theme config
    let mut emitters = Vec::new();
    for (i, light) in lighting.all_lights.iter().enumerate() {
        // Torch sparks emit from above the flame tip (top of torch)
        let spark_pos = vec3(light.position.x, 1.35, light.position.z);
        emitters.push(ParticleEmitter::new(spark_pos, td.torch_particles.clone()));
        // Ambient dust particles float around mid-corridor height
        if i % 5 == 0 {
            let dust_pos = vec3(light.position.x, 0.8, light.position.z);
            emitters.push(ParticleEmitter::new(dust_pos, td.ambient_particles.clone()));
        }
    }

    (chunks, wall_mat, floor_mat, ceiling_mat, lighting, billboards, emitters)
}

#[macroquad::main(window_conf)]
async fn main() {
    // Generate maze
    let seed = (macroquad::time::get_time() * 1000.0) as u64;
    let maze = generator::generate(LOGICAL_MAZE_W, LOGICAL_MAZE_H, seed);

    // Generate sprite textures for particles
    let particle_tex = Texture2D::from_image(&procgen::sprites::generate_particle_texture());
    particle_tex.set_filter(FilterMode::Linear);

    // Create themes
    let mut theme_mgr = ThemeManager::new(
        vec![
            theme::stone::create(),
            theme::halloween::create(),
            theme::christmas::create(),
        ],
        0.0, // no auto-cycle; use T key
    );

    // Apply initial theme
    let (mut chunks, mut wall_material, mut floor_material, mut ceiling_material, mut lighting, mut billboard_sprites, emitters) =
        apply_theme(&theme_mgr, &maze);

    // Post-processing pipeline
    let mut postfx = PostProcessPipeline::new().expect("Failed to create post-processing pipeline");
    {
        let td = theme_mgr.current();
        postfx.bloom_intensity = td.bloom_intensity;
        postfx.bloom_threshold = td.bloom_threshold;
        postfx.chromatic_amount = td.chromatic_amount;
        postfx.vignette_strength = td.vignette_strength;
    }

    // Billboard renderer
    let billboard_renderer = BillboardRenderer::new().expect("Failed to create billboard renderer");

    // Particle system
    let mut particle_system = ParticleSystem::new(particle_tex).expect("Failed to create particle system");
    particle_system.emitters = emitters;

    // Lighting
    let mut time_of_day = TimeOfDay::new(300.0);

    // Navigation
    let mut navigator = AutoNavigator::new(&maze, (1, 1));
    let start_pos = navigator.world_position();
    let start_yaw = navigator.yaw;
    let mut camera = FirstPersonCamera::new(start_pos, start_yaw);

    let mut manual_mode = false;
    let mut jump_scare_cooldown = 0.0f32;
    let mut parallax_enabled = true;
    let mut jump_scare_flash = 0.0f32;
    let mut fullscreen = false;

    // Auto theme cycling timer
    let mut theme_timer = 0.0f32;
    let theme_cycle_secs = 120.0; // Switch theme every 2 minutes

    // Scrolltext
    let scroll_text = "/// MACRO MAZE /// A DEMOSCENE TRIBUTE IN RUST + MACROQUAD /// PROCEDURAL TEXTURES /// REAL-TIME LIGHTING /// BLOOM + VIGNETTE + CHROMATIC ABERRATION /// CRT SCANLINES /// THREE THEMES: STONE DUNGEON - HALLOWEEN - CHRISTMAS /// ALL TEXTURES AND SPRITES GENERATED AT RUNTIME /// NO EXTERNAL ASSETS /// PRESS T TO CHANGE THEME /// PRESS 1-4 TO TOGGLE EFFECTS /// TAB FOR MANUAL MODE /// ";
    let mut scroll_offset = 0.0f32;

    // Maze regeneration seed counter
    let mut _maze_seed = seed;

    loop {
        let dt = get_frame_time();
        let time = get_time() as f32;

        // --- Input ---
        if is_key_pressed(KeyCode::Tab) {
            manual_mode = !manual_mode;
            if manual_mode {
                set_cursor_grab(true);
                show_mouse(false);
            } else {
                set_cursor_grab(false);
                show_mouse(true);
            }
        }

        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        // Fullscreen toggle
        if is_key_pressed(KeyCode::F11) || is_key_pressed(KeyCode::F) {
            fullscreen = !fullscreen;
            set_fullscreen(fullscreen);
        }

        // New maze
        if is_key_pressed(KeyCode::N) {
            _maze_seed += 1;
            // Note: can't reassign maze here due to borrow patterns.
            // In a production version this would regenerate. For now N is a no-op placeholder.
        }

        // Auto theme cycling
        theme_timer += dt;
        if theme_timer >= theme_cycle_secs {
            theme_timer = 0.0;
            theme_mgr.next_theme();
            let result = apply_theme(&theme_mgr, &maze);
            chunks = result.0;
            wall_material = result.1;
            floor_material = result.2;
            ceiling_material = result.3;
            lighting = result.4;
            billboard_sprites = result.5;
            particle_system.emitters = result.6;

            let td = theme_mgr.current();
            postfx.bloom_intensity = td.bloom_intensity;
            postfx.bloom_threshold = td.bloom_threshold;
            postfx.chromatic_amount = td.chromatic_amount;
            postfx.vignette_strength = td.vignette_strength;
        }

        // Manual theme cycling
        if is_key_pressed(KeyCode::T) {
            theme_timer = 0.0; // reset auto-cycle timer
            theme_mgr.next_theme();
            let result = apply_theme(&theme_mgr, &maze);
            chunks = result.0;
            wall_material = result.1;
            floor_material = result.2;
            ceiling_material = result.3;
            lighting = result.4;
            billboard_sprites = result.5;
            particle_system.emitters = result.6;

            let td = theme_mgr.current();
            postfx.bloom_intensity = td.bloom_intensity;
            postfx.bloom_threshold = td.bloom_threshold;
            postfx.chromatic_amount = td.chromatic_amount;
            postfx.vignette_strength = td.vignette_strength;
        }

        // Effect toggles
        if is_key_pressed(KeyCode::Key1) {
            postfx.bloom_enabled = !postfx.bloom_enabled;
        }
        if is_key_pressed(KeyCode::Key2) {
            postfx.vignette_strength = if postfx.vignette_strength > 0.1 { 0.0 } else { 1.8 };
        }
        if is_key_pressed(KeyCode::Key3) {
            postfx.chromatic_amount = if postfx.chromatic_amount > 0.01 { 0.0 } else { 0.3 };
        }
        if is_key_pressed(KeyCode::Key4) {
            postfx.crt_enabled = !postfx.crt_enabled;
        }
        if is_key_pressed(KeyCode::Key5) {
            parallax_enabled = !parallax_enabled;
        }

        // --- Update ---
        if manual_mode {
            // Mouse look (negate X so moving mouse right turns camera right)
            let (mouse_dx, mouse_dy) = mouse_delta_position().into();
            camera.yaw -= mouse_dx * 3.0;
            camera.pitch -= mouse_dy * 3.0;
            camera.pitch = camera.pitch.clamp(-1.2, 1.2);

            let speed = 6.0 * dt;
            let forward = camera.forward();
            let right = camera.right();
            let move_fwd = vec3(forward.x, 0.0, forward.z).normalize_or_zero() * speed;
            let move_right = vec3(right.x, 0.0, right.z).normalize_or_zero() * speed;

            let mut new_pos = camera.position;
            if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
                new_pos += move_fwd;
            }
            if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
                new_pos -= move_fwd;
            }
            if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
                new_pos -= move_right;
            }
            if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
                new_pos += move_right;
            }

            // Wall collision: only move if the target cell is a passage
            // Check with a small margin so the camera doesn't clip into walls
            let margin = 0.3;
            let check_points = [
                vec3(new_pos.x + margin, 0.0, new_pos.z),
                vec3(new_pos.x - margin, 0.0, new_pos.z),
                vec3(new_pos.x, 0.0, new_pos.z + margin),
                vec3(new_pos.x, 0.0, new_pos.z - margin),
            ];
            let mut blocked = false;
            for p in &check_points {
                let gx = (p.x / CELL_SIZE).round() as usize;
                let gz = (p.z / CELL_SIZE).round() as usize;
                if !maze.is_passage(gx, gz) {
                    blocked = true;
                    break;
                }
            }
            if !blocked {
                camera.position = new_pos;
            }
            camera.position.y = renderer::camera::EYE_HEIGHT;

            // Sync target to current position so update() smoothing doesn't fight us
            camera.set_target(camera.position, camera.yaw);
        } else {
            navigator.update(dt, &maze);
            camera.set_target(navigator.world_position(), navigator.yaw);
        }

        camera.update(dt);
        time_of_day.update(dt);
        lighting.update(camera.position, time);
        particle_system.update(dt);

        // Jump scare logic
        jump_scare_cooldown -= dt;
        jump_scare_flash = (jump_scare_flash - dt * 3.0).max(0.0);
        for sprite in &billboard_sprites {
            let dist = (sprite.position - camera.position).length();
            if dist < 3.0 && jump_scare_cooldown <= 0.0 {
                jump_scare_flash = 1.0;
                jump_scare_cooldown = 30.0;
                postfx.chromatic_amount = 1.5;
            }
        }
        if jump_scare_flash <= 0.0 && postfx.chromatic_amount > 0.5 {
            postfx.chromatic_amount *= 0.95;
            if postfx.chromatic_amount < 0.4 {
                postfx.chromatic_amount = theme_mgr.current().chromatic_amount;
            }
        }

        // Compute lighting params with theme overrides
        let td = theme_mgr.current();
        let base_ambient = time_of_day.ambient_color() + td.ambient_boost;
        let fog_col = td.fog_color_override.unwrap_or_else(|| time_of_day.fog_color());
        let fog_dens = time_of_day.fog_density() * td.fog_density_mult;
        let cam_pos = camera.position;
        let cam_fwd = camera.forward();
        let cam_right = camera.right();

        // --- Render Pass 1: Scene to render target ---
        let base_cam = camera.to_camera3d(None);
        let scene_cam = postfx.begin_scene(&base_cam);
        set_camera(&scene_cam);

        clear_background(Color::from_rgba(
            (fog_col.x * 255.0) as u8,
            (fog_col.y * 255.0) as u8,
            (fog_col.z * 255.0) as u8,
            255,
        ));

        // Draw maze chunks
        for chunk in &chunks {
            if !chunk_visible(chunk, cam_pos, cam_fwd) {
                continue;
            }

            if !chunk.wall_mesh.vertices.is_empty() {
                gl_use_material(&wall_material);
                lighting.upload_to_material(&wall_material, base_ambient, fog_col, fog_dens, cam_pos, parallax_enabled);
                draw_mesh(&chunk.wall_mesh);
            }
            if !chunk.floor_mesh.vertices.is_empty() {
                gl_use_material(&floor_material);
                lighting.upload_to_material(&floor_material, base_ambient, fog_col, fog_dens, cam_pos, false);
                draw_mesh(&chunk.floor_mesh);
            }
            if !chunk.ceiling_mesh.vertices.is_empty() {
                gl_use_material(&ceiling_material);
                lighting.upload_to_material(&ceiling_material, base_ambient, fog_col, fog_dens, cam_pos, false);
                draw_mesh(&chunk.ceiling_mesh);
            }
        }

        // Draw particles and billboards using the wall material (which has
        // working depth test). The wall material's lighting shader will apply
        // vertex color * texture * lighting, giving particles their color
        // through vertex color tinting.
        gl_use_material(&wall_material);
        lighting.upload_to_material(&wall_material, base_ambient, fog_col, fog_dens, cam_pos, false);
        let particle_meshes = particle_system.build_meshes(cam_pos);
        for mesh in &particle_meshes {
            draw_mesh(mesh);
        }

        gl_use_default_material();

        // Draw billboards
        billboard_renderer.draw(&mut billboard_sprites, cam_pos, cam_right, fog_col, fog_dens);

        // --- Post-processing ---
        postfx.finish();

        // Jump scare flash
        if jump_scare_flash > 0.0 {
            draw_rectangle(
                0.0,
                0.0,
                screen_width(),
                screen_height(),
                Color::from_rgba(200, 20, 20, (jump_scare_flash * 120.0) as u8),
            );
        }

        // --- 2D overlay ---
        let fps = get_fps();
        draw_text(
            &format!(
                "FPS: {} | {} | {:?} | T:theme 1-5:fx F:full | Tab:manual | Esc:quit",
                fps,
                td.name,
                time_of_day.phase()
            ),
            10.0,
            20.0,
            16.0,
            WHITE,
        );
        if manual_mode {
            draw_text("MANUAL MODE (WASD + Mouse)", 10.0, 40.0, 20.0, YELLOW);
        }

        // Debug minimap (top-right corner)
        {
            let map_size = 160.0;
            let map_x = screen_width() - map_size - 10.0;
            let map_y = 10.0;
            let cell_px = map_size / maze.width as f32;

            // Background
            draw_rectangle(map_x, map_y, map_size, map_size * (maze.height as f32 / maze.width as f32), Color::from_rgba(0, 0, 0, 180));

            // Draw maze cells
            for gy in 0..maze.height {
                for gx in 0..maze.width {
                    if !maze.is_passage(gx, gy) {
                        draw_rectangle(
                            map_x + gx as f32 * cell_px,
                            map_y + gy as f32 * cell_px,
                            cell_px,
                            cell_px,
                            Color::from_rgba(80, 80, 80, 200),
                        );
                    }
                }
            }

            // Draw camera position
            let cam_gx = cam_pos.x / CELL_SIZE;
            let cam_gz = cam_pos.z / CELL_SIZE;
            draw_circle(
                map_x + cam_gx * cell_px,
                map_y + cam_gz * cell_px,
                3.0,
                Color::from_rgba(255, 50, 50, 255),
            );

            // Draw camera direction
            let dir_len = 6.0;
            draw_line(
                map_x + cam_gx * cell_px,
                map_y + cam_gz * cell_px,
                map_x + cam_gx * cell_px + cam_fwd.x * dir_len,
                map_y + cam_gz * cell_px + cam_fwd.z * dir_len,
                2.0,
                Color::from_rgba(255, 255, 50, 255),
            );
        }

        // Demoscene scrolltext at bottom with sine wave
        scroll_offset += dt * 120.0;
        if scroll_offset > scroll_text.len() as f32 * 10.0 {
            scroll_offset = -screen_width();
        }
        let scroll_y = screen_height() - 30.0;
        let text_chars: Vec<char> = scroll_text.chars().collect();
        let char_width = 10.0;
        let visible_start = (scroll_offset / char_width) as i32;
        let visible_count = (screen_width() / char_width) as i32 + 2;

        for i in 0..visible_count {
            let char_idx = (visible_start + i) as usize % text_chars.len();
            let x = (i as f32 * char_width) - (scroll_offset % char_width);
            let wave = (time * 3.0 + x * 0.03).sin() * 8.0;
            let c = text_chars[char_idx];
            let hue = ((x + scroll_offset) * 0.005) % 1.0;
            let color = Color::from_rgba(
                (((hue * 6.0).sin() * 0.5 + 0.5) * 200.0 + 55.0) as u8,
                (((hue * 6.0 + 2.0).sin() * 0.5 + 0.5) * 200.0 + 55.0) as u8,
                (((hue * 6.0 + 4.0).sin() * 0.5 + 0.5) * 200.0 + 55.0) as u8,
                200,
            );
            draw_text(
                &c.to_string(),
                x,
                scroll_y + wave,
                22.0,
                color,
            );
        }

        next_frame().await
    }
}
