use macroquad::prelude::*;
use macroquad::miniquad::{Comparison, PipelineParams};


const BILLBOARD_VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;

uniform mat4 Model;
uniform mat4 Projection;

varying vec2 v_uv;
varying vec3 v_world_pos;
varying vec4 v_color;

void main() {
    vec4 world = Model * vec4(position, 1.0);
    v_world_pos = world.xyz;
    v_uv = texcoord;
    v_color = color0 / 255.0;
    gl_Position = Projection * world;
}
"#;

const BILLBOARD_FRAGMENT: &str = r#"#version 100
precision mediump float;
varying vec2 v_uv;
varying vec3 v_world_pos;
varying vec4 v_color;

uniform sampler2D Texture;
uniform vec3 fog_color;
uniform float fog_density;
uniform vec3 camera_pos;

void main() {
    vec4 tex = texture2D(Texture, v_uv);
    if (tex.a < 0.3) discard;

    vec3 color = tex.rgb * v_color.rgb;

    // Distance fog
    float dist = length(v_world_pos - camera_pos);
    float fog = 1.0 - exp(-dist * fog_density);
    color = mix(color, fog_color, fog);

    gl_FragColor = vec4(color, tex.a * v_color.a);
}
"#;

pub struct BillboardSprite {
    pub position: Vec3,
    pub size: Vec2,
    pub texture: Texture2D,
    pub tint: Color,
}

pub struct BillboardRenderer {
    material: Material,
}

impl BillboardRenderer {
    pub fn new() -> Result<Self, macroquad::Error> {
        let material = load_material(
            ShaderSource::Glsl {
                vertex: BILLBOARD_VERTEX,
                fragment: BILLBOARD_FRAGMENT,
            },
            MaterialParams {
                uniforms: vec![
                    UniformDesc::new("fog_color", UniformType::Float3),
                    UniformDesc::new("fog_density", UniformType::Float1),
                    UniformDesc::new("camera_pos", UniformType::Float3),
                ],
                pipeline_params: PipelineParams {
                    depth_test: Comparison::LessOrEqual,
                    depth_write: true,
                    ..Default::default()
                },
                ..Default::default()
            },
        )?;

        Ok(Self { material })
    }

    pub fn draw(
        &self,
        sprites: &mut Vec<BillboardSprite>,
        camera_pos: Vec3,
        camera_right: Vec3,
        fog_color: Vec3,
        fog_density: f32,
    ) {
        if sprites.is_empty() {
            return;
        }

        // Sort back-to-front for correct alpha blending
        sprites.sort_by(|a, b| {
            let da = (a.position - camera_pos).length_squared();
            let db = (b.position - camera_pos).length_squared();
            db.partial_cmp(&da).unwrap()
        });

        gl_use_material(&self.material);
        self.material.set_uniform("fog_color", fog_color);
        self.material.set_uniform("fog_density", fog_density);
        self.material.set_uniform("camera_pos", camera_pos);

        let camera_up = Vec3::Y;

        for sprite in sprites.iter() {
            let half_w = sprite.size.x * 0.5;
            let half_h = sprite.size.y * 0.5;

            let right = camera_right * half_w;
            let up = camera_up * half_h;

            let base = sprite.position;
            let bl = base - right;
            let br = base + right;
            let tr = base + right + up * 2.0;
            let tl = base - right + up * 2.0;

            let c = [
                (sprite.tint.r * 255.0) as u8,
                (sprite.tint.g * 255.0) as u8,
                (sprite.tint.b * 255.0) as u8,
                (sprite.tint.a * 255.0) as u8,
            ];

            let mesh = Mesh {
                vertices: vec![
                    Vertex { position: bl, uv: vec2(0.0, 1.0), color: c, normal: vec4(0.0, 0.0, 1.0, 0.0) },
                    Vertex { position: br, uv: vec2(1.0, 1.0), color: c, normal: vec4(0.0, 0.0, 1.0, 0.0) },
                    Vertex { position: tr, uv: vec2(1.0, 0.0), color: c, normal: vec4(0.0, 0.0, 1.0, 0.0) },
                    Vertex { position: tl, uv: vec2(0.0, 0.0), color: c, normal: vec4(0.0, 0.0, 1.0, 0.0) },
                ],
                indices: vec![0, 1, 2, 0, 2, 3],
                texture: Some(sprite.texture.clone()),
            };
            draw_mesh(&mesh);
        }

        gl_use_default_material();
    }
}
