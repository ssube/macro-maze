use macroquad::prelude::*;

pub const EYE_HEIGHT: f32 = 0.8;

pub struct FirstPersonCamera {
    pub position: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    target_position: Vec3,
    target_yaw: f32,
    bob_phase: f32,
    bob_amplitude: f32,
    is_moving: bool,
}

impl FirstPersonCamera {
    pub fn new(position: Vec3, yaw: f32) -> Self {
        let pos = vec3(position.x, EYE_HEIGHT, position.z);
        Self {
            position: pos,
            yaw,
            pitch: 0.0,
            target_position: pos,
            target_yaw: yaw,
            bob_phase: 0.0,
            bob_amplitude: 0.04,
            is_moving: false,
        }
    }

    pub fn set_target(&mut self, world_pos: Vec3, yaw: f32) {
        self.target_position = vec3(world_pos.x, EYE_HEIGHT, world_pos.z);

        // Handle yaw wraparound for target
        let mut diff = yaw - self.target_yaw;
        if diff > std::f32::consts::PI {
            diff -= 2.0 * std::f32::consts::PI;
        }
        if diff < -std::f32::consts::PI {
            diff += 2.0 * std::f32::consts::PI;
        }
        self.target_yaw += diff;

        let moved = (self.target_position - self.position).length() > 0.01;
        self.is_moving = moved;
    }

    pub fn update(&mut self, dt: f32) {
        // Frame-rate independent exponential smoothing
        let smoothing = 1.0 - 0.03f32.powf(dt * 60.0);

        self.position = self.position.lerp(self.target_position, smoothing);
        self.yaw += (self.target_yaw - self.yaw) * smoothing;

        // Head bob when moving
        if self.is_moving {
            self.bob_phase += dt * 8.0;
        } else {
            // Slowly return to center
            self.bob_phase += dt * 2.0;
            self.bob_amplitude = self.bob_amplitude * 0.95;
        }
        if self.is_moving {
            self.bob_amplitude = self.bob_amplitude * 0.95 + 0.04 * 0.05;
        }
    }

    pub fn forward(&self) -> Vec3 {
        vec3(
            self.yaw.cos() * self.pitch.cos(),
            self.pitch.sin(),
            self.yaw.sin() * self.pitch.cos(),
        )
    }

    pub fn right(&self) -> Vec3 {
        self.forward().cross(Vec3::Y).normalize()
    }

    pub fn to_camera3d(&self, render_target: Option<RenderTarget>) -> Camera3D {
        let bob_y = self.bob_amplitude * (self.bob_phase).sin();
        let bob_x = self.bob_amplitude * 0.5 * (self.bob_phase * 0.5).sin();

        let eye = self.position + vec3(0.0, bob_y, 0.0) + self.right() * bob_x;
        let target = eye + self.forward();

        Camera3D {
            position: eye,
            target,
            up: Vec3::Y,
            fovy: 70.0f32.to_radians(),
            render_target,
            ..Default::default()
        }
    }
}
