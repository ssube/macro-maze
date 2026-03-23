/// Simple hash-based value noise for procedural texture generation.

/// Deterministic hash of 2D integer coordinates.
fn hash2d(x: i32, y: i32) -> f32 {
    let mut n = (x.wrapping_mul(374761393).wrapping_add(y.wrapping_mul(668265263))) as u32;
    n = (n ^ (n >> 13)).wrapping_mul(1274126177);
    n = n ^ (n >> 16);
    (n & 0x7FFFFFFF) as f32 / 0x7FFFFFFF as f32
}

/// Smooth interpolation (Hermite).
fn smoothstep(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// 2D value noise in range [0, 1].
pub fn value_noise(x: f32, y: f32) -> f32 {
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = x - ix as f32;
    let fy = y - iy as f32;

    let sx = smoothstep(fx);
    let sy = smoothstep(fy);

    let n00 = hash2d(ix, iy);
    let n10 = hash2d(ix + 1, iy);
    let n01 = hash2d(ix, iy + 1);
    let n11 = hash2d(ix + 1, iy + 1);

    let nx0 = n00 + (n10 - n00) * sx;
    let nx1 = n01 + (n11 - n01) * sx;

    nx0 + (nx1 - nx0) * sy
}

/// Fractal Brownian Motion (layered noise).
pub fn fbm(x: f32, y: f32, octaves: u32) -> f32 {
    let mut value = 0.0f32;
    let mut amplitude = 0.5f32;
    let mut frequency = 1.0f32;
    let mut max_value = 0.0f32;

    for _ in 0..octaves {
        value += amplitude * value_noise(x * frequency, y * frequency);
        max_value += amplitude;
        amplitude *= 0.5;
        frequency *= 2.0;
    }

    value / max_value
}

/// Hash for per-brick color variation.
pub fn hash_int2(x: i32, y: i32) -> f32 {
    hash2d(x.wrapping_mul(127), y.wrapping_mul(311))
}
