use macroquad::prelude::*;

#[derive(Clone, Copy, Debug)]
pub enum TimePhase {
    Dawn,
    Day,
    Dusk,
    Night,
}

pub struct TimeOfDay {
    /// 0.0..1.0 full day cycle
    pub cycle: f32,
    /// Seconds per full day cycle
    pub day_length: f32,
}

impl TimeOfDay {
    pub fn new(day_length: f32) -> Self {
        Self {
            cycle: 0.0,
            day_length,
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.cycle += dt / self.day_length;
        if self.cycle > 1.0 {
            self.cycle -= 1.0;
        }
    }

    pub fn phase(&self) -> TimePhase {
        match self.cycle {
            c if c < 0.2 => TimePhase::Dawn,
            c if c < 0.45 => TimePhase::Day,
            c if c < 0.55 => TimePhase::Dusk,
            _ => TimePhase::Night,
        }
    }

    /// Ambient light intensity 0..1
    pub fn ambient_intensity(&self) -> f32 {
        // Sinusoidal curve: brightest at noon (cycle=0.33), darkest at midnight (cycle=0.75)
        let t = self.cycle * std::f32::consts::TAU;
        let base = (t - std::f32::consts::FRAC_PI_2).sin() * 0.5 + 0.5;
        // Indoor maze: keep a decent minimum ambient so corridors are visible
        0.12 + base * 0.18
    }

    /// Ambient color (warm for dawn/dusk, cool for night, neutral for day)
    pub fn ambient_color(&self) -> Vec3 {
        let intensity = self.ambient_intensity();
        match self.phase() {
            TimePhase::Dawn => vec3(1.0, 0.85, 0.7) * intensity,
            TimePhase::Day => vec3(0.9, 0.9, 1.0) * intensity,
            TimePhase::Dusk => vec3(1.0, 0.7, 0.5) * intensity,
            TimePhase::Night => vec3(0.4, 0.5, 0.8) * intensity,
        }
    }

    /// Fog color
    pub fn fog_color(&self) -> Vec3 {
        match self.phase() {
            TimePhase::Dawn => vec3(0.15, 0.1, 0.08),
            TimePhase::Day => vec3(0.08, 0.08, 0.1),
            TimePhase::Dusk => vec3(0.12, 0.08, 0.05),
            TimePhase::Night => vec3(0.02, 0.03, 0.06),
        }
    }

    pub fn fog_density(&self) -> f32 {
        match self.phase() {
            TimePhase::Dawn => 0.08,
            TimePhase::Day => 0.06,
            TimePhase::Dusk => 0.09,
            TimePhase::Night => 0.1,
        }
    }
}
