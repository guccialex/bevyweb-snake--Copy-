use bevy::prelude::{Resource, Vec3};
use core::f32::consts::PI;
use rand::{rngs::StdRng, Rng as _, SeedableRng as _};

pub const MAX_SIM_DT: f32 = 0.033;
const MIN_RESPONSE_TIME: f32 = 1.0e-4;
pub const WIND_SMOOTHING: f32 = 0.25;

#[derive(Debug, Clone, Copy)]
pub struct CurlOctave {
    pub wave_number: f32,
    pub angular_velocity: f32,
    pub amplitude: f32,
}

impl CurlOctave {
    pub const fn new(wave_number: f32, angular_velocity: f32, amplitude: f32) -> Self {
        Self {
            wave_number,
            angular_velocity,
            amplitude,
        }
    }
}

#[derive(Resource, Debug)]
pub struct ParticleBox {
    pub half_extents: Vec3,
    pub particle_size: f32,
    pub base_wind: Vec3,
    pub response_time: f32,
    pub gravity: f32,
    pub linear_drag: f32,
    pub time_scale: f32,
    pub gust_amp: f32,
    pub gust_freq: f32,
    pub turbulence_amp: f32,
    octaves: Vec<CurlOctave>,
    spawn_seed: u64,
    center: Vec3,
    sim_time: f32,
    rng: StdRng,
}

impl Default for ParticleBox {
    fn default() -> Self {
        let spawn_seed = 12_345;
        Self {
            half_extents: Vec3::new(50.0, 20.0, 50.0),
            particle_size: 0.1,
            base_wind: Vec3::new(6.0, 0.6, 0.0),
            response_time: 0.8,
            gravity: -4.8,
            linear_drag: 0.0,
            time_scale: 1.0,
            gust_amp: 0.8,
            gust_freq: 0.05,
            turbulence_amp: 1.0,
            octaves: default_octaves().to_vec(),
            spawn_seed,
            center: Vec3::ZERO,
            sim_time: 0.0,
            rng: StdRng::seed_from_u64(spawn_seed),
        }
    }
}

impl ParticleBox {
    pub fn center(&self) -> Vec3 {
        self.center
    }

    pub fn set_center(&mut self, center: Vec3) {
        self.center = center;
    }

    pub fn reset(&mut self) {
        self.sim_time = 0.0;
        self.rng = StdRng::seed_from_u64(self.spawn_seed);
    }

    pub fn effective_dt(&self, raw_dt: f32) -> f32 {
        (raw_dt * self.time_scale).min(MAX_SIM_DT)
    }

    pub fn sim_time(&self) -> f32 {
        self.sim_time
    }

    pub fn advance_time(&mut self, dt: f32) {
        self.sim_time += dt;
    }

    pub fn random_position(&mut self) -> Vec3 {
        let local = Vec3::new(
            self.rng
                .random_range(-self.half_extents.x..self.half_extents.x),
            self.rng
                .random_range(-self.half_extents.y..self.half_extents.y),
            self.rng
                .random_range(-self.half_extents.z..self.half_extents.z),
        );
        self.center + local
    }

    pub fn particle_scale(&self) -> Vec3 {
        Vec3::splat(self.particle_size)
    }

    pub fn sample_wind(&self, position: Vec3) -> Vec3 {
        let gust =
            1.0 + self.gust_amp * 0.5 * (1.0 + (2.0 * PI * self.gust_freq * self.sim_time).sin());
        let strength_scale = self.turbulence_amp * gust;

        let mut accum = Vec3::ZERO;
        for octave in &self.octaves {
            let phase = octave.angular_velocity * self.sim_time;
            let w = octave.wave_number;
            let strength = -octave.amplitude * w * strength_scale;
            accum.x += strength * (w * position.z + phase).cos();
            accum.y += strength * 1.1 * (w * position.x + phase).cos();
            accum.z += strength * 0.9 * (w * position.y + phase).cos();
        }

        self.base_wind + accum
    }

    pub fn acceleration(&self, velocity: Vec3, target_wind: Vec3) -> Vec3 {
        let inv_response_time = 1.0 / self.response_time.max(MIN_RESPONSE_TIME);
        let mut acc = (target_wind - velocity) * inv_response_time;
        acc.y += self.gravity;
        acc -= velocity * self.linear_drag;
        acc
    }

    pub fn half_extents(&self) -> Vec3 {
        self.half_extents
    }

    pub fn base_wind(&self) -> Vec3 {
        self.base_wind
    }
}

pub fn wrap_at_extents(position: &mut Vec3, center: Vec3, half_extents: Vec3) {
    let mut local = *position - center;

    for (value, bound) in [
        (&mut local.x, half_extents.x),
        (&mut local.y, half_extents.y),
        (&mut local.z, half_extents.z),
    ] {
        let span = 2.0 * bound;
        if *value < -bound {
            *value += span;
        } else if *value > bound {
            *value -= span;
        }
    }

    *position = local + center;
}

fn default_octaves() -> [CurlOctave; 2] {
    [
        CurlOctave::new(0.30, 0.6, 8.0),
        CurlOctave::new(0.75, 1.2, 4.0),
    ]
}
