use macroquad::prelude::*;
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Comparison, Equation, PipelineParams};


const PARTICLE_VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;

uniform mat4 Model;
uniform mat4 Projection;

varying vec2 v_uv;
varying vec4 v_color;

void main() {
    v_uv = texcoord;
    v_color = color0 / 255.0;
    gl_Position = Projection * Model * vec4(position, 1.0);
}
"#;

const PARTICLE_FRAGMENT: &str = r#"#version 100
precision mediump float;
varying vec2 v_uv;
varying vec4 v_color;

uniform sampler2D Texture;

void main() {
    vec4 tex = texture2D(Texture, v_uv);
    gl_FragColor = tex * v_color;
}
"#;

struct Particle {
    position: Vec3,
    velocity: Vec3,
    life: f32,
    max_life: f32,
    size: f32,
    color_start: Color,
    color_end: Color,
}

#[derive(Clone)]
pub struct ParticleConfig {
    pub max_particles: usize,
    pub spawn_rate: f32,
    pub life_range: (f32, f32),
    pub speed_range: (f32, f32),
    pub size_range: (f32, f32),
    pub direction: Vec3,
    pub spread: f32,
    pub gravity: Vec3,
    pub color_start: Color,
    pub color_end: Color,
}

impl Default for ParticleConfig {
    fn default() -> Self {
        Self {
            max_particles: 100,
            spawn_rate: 10.0,
            life_range: (1.0, 3.0),
            speed_range: (0.3, 1.0),
            size_range: (0.05, 0.15),
            direction: Vec3::Y,
            spread: 0.5,
            gravity: vec3(0.0, -0.5, 0.0),
            color_start: Color::from_rgba(255, 200, 50, 200),
            color_end: Color::from_rgba(255, 50, 10, 0),
        }
    }
}

pub struct ParticleEmitter {
    pub position: Vec3,
    pub config: ParticleConfig,
    particles: Vec<Particle>,
    spawn_accumulator: f32,
    rng_state: u64,
}

impl ParticleEmitter {
    pub fn new(position: Vec3, config: ParticleConfig) -> Self {
        Self {
            position,
            config,
            particles: Vec::new(),
            spawn_accumulator: 0.0,
            rng_state: (position.x * 1000.0) as u64 ^ (position.z * 3000.0) as u64,
        }
    }

    fn rand_f32(&mut self) -> f32 {
        self.rng_state = self.rng_state.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((self.rng_state >> 33) & 0xFFFFFF) as f32 / 0xFFFFFF as f32
    }

    fn rand_range(&mut self, min: f32, max: f32) -> f32 {
        min + self.rand_f32() * (max - min)
    }

    pub fn update(&mut self, dt: f32) {
        // Spawn new particles
        self.spawn_accumulator += self.config.spawn_rate * dt;
        while self.spawn_accumulator >= 1.0 && self.particles.len() < self.config.max_particles {
            self.spawn_accumulator -= 1.0;
            self.spawn_particle();
        }

        // Update existing particles
        for p in &mut self.particles {
            p.life -= dt;
            p.velocity += self.config.gravity * dt;
            p.position += p.velocity * dt;
        }

        // Remove dead particles
        self.particles.retain(|p| p.life > 0.0);
    }

    fn spawn_particle(&mut self) {
        let life = self.rand_range(self.config.life_range.0, self.config.life_range.1);
        let speed = self.rand_range(self.config.speed_range.0, self.config.speed_range.1);
        let size = self.rand_range(self.config.size_range.0, self.config.size_range.1);

        // Random direction within cone
        let spread = self.config.spread;
        let dx = self.rand_range(-spread, spread);
        let dy = self.rand_range(0.0, 1.0);
        let dz = self.rand_range(-spread, spread);
        let dir = (self.config.direction + vec3(dx, dy, dz)).normalize_or_zero();

        let ox = self.rand_range(-0.05, 0.05);
        let oy = self.rand_range(-0.02, 0.02);
        let oz = self.rand_range(-0.05, 0.05);

        self.particles.push(Particle {
            position: self.position + vec3(ox, oy, oz),
            velocity: dir * speed,
            life,
            max_life: life,
            size,
            color_start: self.config.color_start,
            color_end: self.config.color_end,
        });
    }
}

pub struct ParticleSystem {
    pub emitters: Vec<ParticleEmitter>,
    material: Material,
    particle_texture: Texture2D,
}

impl ParticleSystem {
    pub fn new(particle_texture: Texture2D) -> Result<Self, macroquad::Error> {
        let material = load_material(
            ShaderSource::Glsl {
                vertex: PARTICLE_VERTEX,
                fragment: PARTICLE_FRAGMENT,
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    depth_test: Comparison::LessOrEqual,
                    depth_write: false,
                    color_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::Value(BlendValue::SourceAlpha),
                        BlendFactor::One, // Additive blending
                    )),
                    alpha_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::Zero,
                        BlendFactor::One,
                    )),
                    ..Default::default()
                },
                ..Default::default()
            },
        )?;

        Ok(Self {
            emitters: Vec::new(),
            material,
            particle_texture,
        })
    }

    pub fn update(&mut self, dt: f32) {
        for emitter in &mut self.emitters {
            emitter.update(dt);
        }
    }

    /// Build particle meshes for the current frame. Call this, then draw them
    /// while a material with working depth test is active (e.g. the scene material).
    pub fn build_meshes(&self, camera_pos: Vec3) -> Vec<Mesh> {
        let mut meshes = Vec::new();

        for emitter in &self.emitters {
            for particle in &emitter.particles {
                let t = 1.0 - (particle.life / particle.max_life);

                let r = particle.color_start.r * (1.0 - t) + particle.color_end.r * t;
                let g = particle.color_start.g * (1.0 - t) + particle.color_end.g * t;
                let b = particle.color_start.b * (1.0 - t) + particle.color_end.b * t;
                let a = particle.color_start.a * (1.0 - t) + particle.color_end.a * t;

                let c = [
                    (r * 255.0) as u8,
                    (g * 255.0) as u8,
                    (b * 255.0) as u8,
                    (a * 255.0) as u8,
                ];
                let size = particle.size;

                let to_camera = (camera_pos - particle.position).normalize_or_zero();
                let right = to_camera.cross(Vec3::Y).normalize_or_zero() * size;
                let up = Vec3::Y * size;

                let pos = particle.position;
                let bl = pos - right - up;
                let br = pos + right - up;
                let tr = pos + right + up;
                let tl = pos - right + up;
                let n = vec4(0.0, 0.0, 1.0, 0.0);

                meshes.push(Mesh {
                    vertices: vec![
                        Vertex { position: bl, uv: vec2(0.0, 1.0), color: c, normal: n },
                        Vertex { position: br, uv: vec2(1.0, 1.0), color: c, normal: n },
                        Vertex { position: tr, uv: vec2(1.0, 0.0), color: c, normal: n },
                        Vertex { position: tl, uv: vec2(0.0, 0.0), color: c, normal: n },
                    ],
                    indices: vec![0, 1, 2, 0, 2, 3],
                    texture: Some(self.particle_texture.clone()),
                });
            }
        }

        meshes
    }
}
