use macroquad::prelude::*;
use macroquad::miniquad::PipelineParams;

// ========== POST-PROCESSING VERTEX SHADER ==========
const POST_VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
uniform mat4 Model;
uniform mat4 Projection;
varying vec2 uv;

void main() {
    uv = texcoord;
    gl_Position = Projection * Model * vec4(position, 1.0);
}
"#;

// ========== BLOOM EXTRACT ==========
const BLOOM_EXTRACT_FRAG: &str = r#"#version 100
precision mediump float;
varying vec2 uv;
uniform sampler2D Texture;
uniform float threshold;

void main() {
    vec3 color = texture2D(Texture, uv).rgb;
    float brightness = dot(color, vec3(0.2126, 0.7152, 0.0722));
    vec3 bloom = color * smoothstep(threshold, threshold + 0.3, brightness);
    gl_FragColor = vec4(bloom, 1.0);
}
"#;

// ========== BLOOM BLUR (parameterized direction) ==========
const BLOOM_BLUR_FRAG: &str = r#"#version 100
precision mediump float;
varying vec2 uv;
uniform sampler2D Texture;
uniform vec2 blur_direction;

void main() {
    vec3 result = texture2D(Texture, uv).rgb * 0.227027;

    result += texture2D(Texture, uv + blur_direction * 1.0).rgb * 0.1945946;
    result += texture2D(Texture, uv - blur_direction * 1.0).rgb * 0.1945946;
    result += texture2D(Texture, uv + blur_direction * 2.0).rgb * 0.1216216;
    result += texture2D(Texture, uv - blur_direction * 2.0).rgb * 0.1216216;
    result += texture2D(Texture, uv + blur_direction * 3.0).rgb * 0.054054;
    result += texture2D(Texture, uv - blur_direction * 3.0).rgb * 0.054054;
    result += texture2D(Texture, uv + blur_direction * 4.0).rgb * 0.016216;
    result += texture2D(Texture, uv - blur_direction * 4.0).rgb * 0.016216;

    gl_FragColor = vec4(result, 1.0);
}
"#;

// ========== COMPOSITE (bloom merge + vignette + chromatic aberration + optional CRT) ==========
const COMPOSITE_FRAG: &str = r#"#version 100
precision mediump float;
varying vec2 uv;
uniform sampler2D Texture;
uniform sampler2D bloom_tex;

uniform float bloom_intensity;
uniform float vignette_strength;
uniform float chromatic_amount;
uniform float crt_enabled;
uniform vec2 resolution;
uniform vec4 _Time;

void main() {
    // Chromatic aberration
    vec2 center = uv - 0.5;
    float dist_sq = dot(center, center);
    vec2 offset = center * dist_sq * chromatic_amount;
    float r = texture2D(Texture, uv + offset).r;
    float g = texture2D(Texture, uv).g;
    float b = texture2D(Texture, uv - offset).b;
    vec3 scene = vec3(r, g, b);

    // Add bloom
    vec3 bloom = texture2D(bloom_tex, uv).rgb;
    vec3 color = scene + bloom * bloom_intensity;

    // Vignette
    float vignette = 1.0 - dist_sq * vignette_strength;
    vignette = clamp(vignette * vignette, 0.0, 1.0);
    color *= vignette;

    // CRT scanlines (optional)
    if (crt_enabled > 0.5) {
        // Barrel distortion
        vec2 d = uv * 2.0 - 1.0;
        d *= 1.0 + 0.015 * dot(d, d);
        vec2 duv = d * 0.5 + 0.5;

        if (duv.x >= 0.0 && duv.x <= 1.0 && duv.y >= 0.0 && duv.y <= 1.0) {
            float scanline = sin(duv.y * resolution.y * 3.14159) * 0.5 + 0.5;
            scanline = mix(1.0, scanline, 0.12);
            color *= scanline;

            // Subtle RGB subpixel simulation
            float px = mod(duv.x * resolution.x, 3.0);
            if (px < 1.0) color *= vec3(1.1, 0.95, 0.95);
            else if (px < 2.0) color *= vec3(0.95, 1.1, 0.95);
            else color *= vec3(0.95, 0.95, 1.1);
        }
    }

    // Simple tone mapping
    color = color / (color + vec3(1.0));

    gl_FragColor = vec4(color, 1.0);
}
"#;

pub struct PostProcessPipeline {
    pub scene_rt: RenderTarget,
    pub bloom_a: RenderTarget,
    pub bloom_b: RenderTarget,

    bloom_extract_mat: Material,
    bloom_blur_mat: Material,
    composite_mat: Material,

    pub bloom_enabled: bool,
    pub bloom_intensity: f32,
    pub bloom_threshold: f32,
    pub vignette_strength: f32,
    pub chromatic_amount: f32,
    pub crt_enabled: bool,

    last_width: u32,
    last_height: u32,
}

impl PostProcessPipeline {
    pub fn new() -> Result<Self, macroquad::Error> {
        let w = screen_width() as u32;
        let h = screen_height() as u32;

        let scene_rt = render_target_ex(w, h, RenderTargetParams {
            depth: true,
            ..Default::default()
        });
        scene_rt.texture.set_filter(FilterMode::Linear);

        let bloom_a = render_target(w / 2, h / 2);
        bloom_a.texture.set_filter(FilterMode::Linear);
        let bloom_b = render_target(w / 2, h / 2);
        bloom_b.texture.set_filter(FilterMode::Linear);

        let bloom_extract_mat = load_material(
            ShaderSource::Glsl {
                vertex: POST_VERTEX,
                fragment: BLOOM_EXTRACT_FRAG,
            },
            MaterialParams {
                uniforms: vec![UniformDesc::new("threshold", UniformType::Float1)],
                pipeline_params: PipelineParams::default(),
                ..Default::default()
            },
        )?;

        let bloom_blur_mat = load_material(
            ShaderSource::Glsl {
                vertex: POST_VERTEX,
                fragment: BLOOM_BLUR_FRAG,
            },
            MaterialParams {
                uniforms: vec![UniformDesc::new("blur_direction", UniformType::Float2)],
                pipeline_params: PipelineParams::default(),
                ..Default::default()
            },
        )?;

        let composite_mat = load_material(
            ShaderSource::Glsl {
                vertex: POST_VERTEX,
                fragment: COMPOSITE_FRAG,
            },
            MaterialParams {
                uniforms: vec![
                    UniformDesc::new("bloom_intensity", UniformType::Float1),
                    UniformDesc::new("vignette_strength", UniformType::Float1),
                    UniformDesc::new("chromatic_amount", UniformType::Float1),
                    UniformDesc::new("crt_enabled", UniformType::Float1),
                    UniformDesc::new("resolution", UniformType::Float2),
                ],
                textures: vec!["bloom_tex".to_string()],
                pipeline_params: PipelineParams::default(),
                ..Default::default()
            },
        )?;

        Ok(Self {
            scene_rt,
            bloom_a,
            bloom_b,
            bloom_extract_mat,
            bloom_blur_mat,
            composite_mat,
            bloom_enabled: true,
            bloom_intensity: 0.5,
            bloom_threshold: 0.4,
            vignette_strength: 1.8,
            chromatic_amount: 0.3,
            crt_enabled: false,
            last_width: w,
            last_height: h,
        })
    }

    /// Call this before drawing the scene — sets camera to render into the scene RT.
    pub fn begin_scene(&mut self, camera: &Camera3D) -> Camera3D {
        let w = screen_width() as u32;
        let h = screen_height() as u32;

        // Recreate render targets on resize
        if w != self.last_width || h != self.last_height {
            self.scene_rt = render_target_ex(w, h, RenderTargetParams {
                depth: true,
                ..Default::default()
            });
            self.scene_rt.texture.set_filter(FilterMode::Linear);
            self.bloom_a = render_target(w / 2, h / 2);
            self.bloom_a.texture.set_filter(FilterMode::Linear);
            self.bloom_b = render_target(w / 2, h / 2);
            self.bloom_b.texture.set_filter(FilterMode::Linear);
            self.last_width = w;
            self.last_height = h;
        }

        Camera3D {
            render_target: Some(self.scene_rt.clone()),
            ..*camera
        }
    }

    /// Call this after drawing the scene — runs post-processing passes and draws to screen.
    pub fn finish(&self) {
        let w = screen_width();
        let h = screen_height();

        if self.bloom_enabled {
            // Pass 2: Bloom extract
            let bloom_cam = Camera2D {
                render_target: Some(self.bloom_a.clone()),
                zoom: vec2(1.0, 1.0),
                ..Default::default()
            };
            set_camera(&bloom_cam);
            self.bloom_extract_mat
                .set_uniform("threshold", self.bloom_threshold);
            gl_use_material(&self.bloom_extract_mat);
            draw_texture_ex(
                &self.scene_rt.texture,
                -1.0,
                -1.0,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(2.0, 2.0)),
                    ..Default::default()
                },
            );
            gl_use_default_material();

            // Pass 3: Blur horizontal
            let blur_h_cam = Camera2D {
                render_target: Some(self.bloom_b.clone()),
                zoom: vec2(1.0, 1.0),
                ..Default::default()
            };
            set_camera(&blur_h_cam);
            self.bloom_blur_mat
                .set_uniform("blur_direction", vec2(2.0 / w, 0.0));
            gl_use_material(&self.bloom_blur_mat);
            draw_texture_ex(
                &self.bloom_a.texture,
                -1.0,
                -1.0,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(2.0, 2.0)),
                    ..Default::default()
                },
            );
            gl_use_default_material();

            // Pass 4: Blur vertical
            let blur_v_cam = Camera2D {
                render_target: Some(self.bloom_a.clone()),
                zoom: vec2(1.0, 1.0),
                ..Default::default()
            };
            set_camera(&blur_v_cam);
            self.bloom_blur_mat
                .set_uniform("blur_direction", vec2(0.0, 2.0 / h));
            gl_use_material(&self.bloom_blur_mat);
            draw_texture_ex(
                &self.bloom_b.texture,
                -1.0,
                -1.0,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(2.0, 2.0)),
                    ..Default::default()
                },
            );
            gl_use_default_material();
        }

        // Pass 5: Composite to screen
        set_default_camera();

        self.composite_mat
            .set_uniform("bloom_intensity", if self.bloom_enabled { self.bloom_intensity } else { 0.0f32 });
        self.composite_mat
            .set_uniform("vignette_strength", self.vignette_strength);
        self.composite_mat
            .set_uniform("chromatic_amount", self.chromatic_amount);
        self.composite_mat
            .set_uniform("crt_enabled", if self.crt_enabled { 1.0f32 } else { 0.0f32 });
        self.composite_mat
            .set_uniform("resolution", vec2(w, h));
        self.composite_mat
            .set_texture("bloom_tex", self.bloom_a.texture.clone());

        gl_use_material(&self.composite_mat);
        draw_texture_ex(
            &self.scene_rt.texture,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(w, h)),
                ..Default::default()
            },
        );
        gl_use_default_material();
    }
}
