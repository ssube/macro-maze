use macroquad::prelude::*;
use macroquad::miniquad::{Comparison, PipelineParams};

// ========== VERTEX SHADER (shared by walls, floors, ceilings) ==========
pub const SCENE_VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 normal;
attribute vec4 color0;

uniform mat4 Model;
uniform mat4 Projection;

varying vec2 v_uv;
varying vec3 v_world_pos;
varying vec3 v_normal;
varying vec4 v_color;

void main() {
    vec4 world = Model * vec4(position, 1.0);
    v_world_pos = world.xyz;
    v_uv = texcoord;
    v_normal = normalize(normal.xyz);
    v_color = color0 / 255.0;
    gl_Position = Projection * world;
}
"#;

// ========== WALL/GEOMETRY FRAGMENT SHADER ==========
pub const SCENE_FRAGMENT: &str = r#"#version 100
precision mediump float;

varying vec2 v_uv;
varying vec3 v_world_pos;
varying vec3 v_normal;
varying vec4 v_color;

uniform sampler2D Texture;
uniform sampler2D normal_map;

// 8 point lights
uniform vec3 light_pos_0; uniform vec3 light_color_0; uniform float light_radius_0;
uniform vec3 light_pos_1; uniform vec3 light_color_1; uniform float light_radius_1;
uniform vec3 light_pos_2; uniform vec3 light_color_2; uniform float light_radius_2;
uniform vec3 light_pos_3; uniform vec3 light_color_3; uniform float light_radius_3;
uniform vec3 light_pos_4; uniform vec3 light_color_4; uniform float light_radius_4;
uniform vec3 light_pos_5; uniform vec3 light_color_5; uniform float light_radius_5;
uniform vec3 light_pos_6; uniform vec3 light_color_6; uniform float light_radius_6;
uniform vec3 light_pos_7; uniform vec3 light_color_7; uniform float light_radius_7;

uniform vec3 ambient_color;
uniform vec3 fog_color;
uniform float fog_density;
uniform vec3 camera_pos;
uniform float parallax_enabled;

uniform vec4 _Time;

// Steep parallax occlusion mapping
// Traces through the height map to find the correct UV offset
const float parallax_depth = 0.08;
const int parallax_steps = 16;

vec2 steep_parallax(vec2 uv, vec3 view_dir_ts) {
    float layer_depth = 1.0 / float(parallax_steps);
    float current_depth = 0.0;
    vec2 delta_uv = view_dir_ts.xy * parallax_depth / float(parallax_steps);
    // Flip direction: we trace INTO the surface
    delta_uv = -delta_uv / max(abs(view_dir_ts.z), 0.001);

    vec2 current_uv = uv;
    float height = 1.0 - texture2D(normal_map, current_uv).a;

    // March through layers until we hit the surface
    for (int i = 0; i < 16; i++) {
        if (current_depth >= height) break;
        current_uv += delta_uv;
        height = 1.0 - texture2D(normal_map, current_uv).a;
        current_depth += layer_depth;
    }

    // Interpolate between last two layers for smoother result
    vec2 prev_uv = current_uv - delta_uv;
    float after = height - current_depth;
    float before = (1.0 - texture2D(normal_map, prev_uv).a) - (current_depth - layer_depth);
    float weight = after / (after - before + 0.0001);
    return mix(current_uv, prev_uv, weight);
}

vec3 compute_light(vec3 light_pos, vec3 light_color, float light_radius, vec3 N, vec3 world_pos) {
    vec3 L = light_pos - world_pos;
    float dist = length(L);
    L = L / dist;
    float atten = max(0.0, 1.0 - dist / light_radius);
    atten = atten * atten;
    float NdotL = max(dot(N, L), 0.0);

    // Specular highlight (Blinn-Phong)
    vec3 V = normalize(camera_pos - world_pos);
    vec3 H = normalize(L + V);
    float spec = pow(max(dot(N, H), 0.0), 48.0) * 0.4;

    return light_color * (NdotL + spec) * atten;
}

void main() {
    vec3 V = normalize(camera_pos - v_world_pos);

    // Construct tangent-space view direction from surface normal
    // For axis-aligned maze walls, tangent space is derived from the face normal
    vec3 N_face = normalize(v_normal);
    // Build tangent frame: pick a tangent perpendicular to the normal
    vec3 tangent = abs(N_face.y) > 0.9
        ? normalize(cross(N_face, vec3(1.0, 0.0, 0.0)))
        : normalize(cross(N_face, vec3(0.0, 1.0, 0.0)));
    vec3 bitangent = cross(N_face, tangent);

    // View direction in tangent space
    vec3 view_ts = vec3(dot(V, tangent), dot(V, bitangent), dot(V, N_face));

    // Apply parallax mapping (steep POM when enabled, simple normal map otherwise)
    vec2 uv;
    if (parallax_enabled > 0.5) {
        uv = steep_parallax(v_uv, view_ts);
    } else {
        uv = v_uv;
    }

    vec4 diffuse = texture2D(Texture, uv);

    // Sample normal map at (possibly parallax-offset) UV
    vec3 nm = texture2D(normal_map, uv).rgb * 2.0 - 1.0;
    vec3 N = normalize(N_face + tangent * nm.x * 0.6 + bitangent * nm.y * 0.6);

    vec3 lighting = ambient_color;

    lighting += compute_light(light_pos_0, light_color_0, light_radius_0, N, v_world_pos);
    lighting += compute_light(light_pos_1, light_color_1, light_radius_1, N, v_world_pos);
    lighting += compute_light(light_pos_2, light_color_2, light_radius_2, N, v_world_pos);
    lighting += compute_light(light_pos_3, light_color_3, light_radius_3, N, v_world_pos);
    lighting += compute_light(light_pos_4, light_color_4, light_radius_4, N, v_world_pos);
    lighting += compute_light(light_pos_5, light_color_5, light_radius_5, N, v_world_pos);
    lighting += compute_light(light_pos_6, light_color_6, light_radius_6, N, v_world_pos);
    lighting += compute_light(light_pos_7, light_color_7, light_radius_7, N, v_world_pos);

    // Apply vertex color as AO multiplier
    vec3 color = diffuse.rgb * lighting * v_color.rgb;

    // Distance fog
    float dist = length(v_world_pos - camera_pos);
    float fog = 1.0 - exp(-dist * fog_density);
    color = mix(color, fog_color, fog);

    gl_FragColor = vec4(color, 1.0);
}
"#;

fn light_uniforms() -> Vec<(String, UniformType)> {
    let mut uniforms = Vec::new();
    for i in 0..8 {
        uniforms.push((format!("light_pos_{}", i), UniformType::Float3));
        uniforms.push((format!("light_color_{}", i), UniformType::Float3));
        uniforms.push((format!("light_radius_{}", i), UniformType::Float1));
    }
    uniforms.push(("ambient_color".to_string(), UniformType::Float3));
    uniforms.push(("fog_color".to_string(), UniformType::Float3));
    uniforms.push(("fog_density".to_string(), UniformType::Float1));
    uniforms.push(("camera_pos".to_string(), UniformType::Float3));
    uniforms.push(("parallax_enabled".to_string(), UniformType::Float1));
    uniforms
}

pub fn create_scene_material(normal_map_tex: Texture2D) -> Result<Material, macroquad::Error> {
    let uniforms: Vec<UniformDesc> = light_uniforms()
        .into_iter()
        .map(|(name, ut)| UniformDesc::new(&name, ut))
        .collect();

    let mat = load_material(
        ShaderSource::Glsl {
            vertex: SCENE_VERTEX,
            fragment: SCENE_FRAGMENT,
        },
        MaterialParams {
            uniforms,
            textures: vec!["normal_map".to_string()],
            pipeline_params: PipelineParams {
                depth_test: Comparison::LessOrEqual,
                depth_write: true,
                ..Default::default()
            },
            ..Default::default()
        },
    )?;

    mat.set_texture("normal_map", normal_map_tex);

    Ok(mat)
}
