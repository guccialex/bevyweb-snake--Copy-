use bevy::prelude::Vec3;
use core::f32::consts::PI;

const MAX_SIM_DT: f32 = 0.033;
const MIN_RESPONSE_TIME: f32 = 1.0e-4;

#[derive(Debug, Clone, Copy)]
pub struct CurlOctave {
    wave_number: f32,
    angular_velocity: f32,
    amplitude: f32,
}

impl CurlOctave {
    pub const fn new(wave_number: f32, angular_velocity: f32, amplitude: f32) -> Self {
        Self {
            wave_number,
            angular_velocity,
            amplitude,
        }
    }

    pub const fn wave_number(&self) -> f32 {
        self.wave_number
    }

    pub const fn angular_velocity(&self) -> f32 {
        self.angular_velocity
    }

    pub const fn amplitude(&self) -> f32 {
        self.amplitude
    }
}

#[derive(Debug, Clone)]
pub struct ParticleSimBoxSettings {
    particle_count: usize,
    particle_size: f32,
    response_time: f32,
    base_wind: Vec3,
    gravity: f32,
    drag_linear: f32,
    time_scale: f32,
    gust_amp: f32,
    gust_freq: f32,
    turbulence_amp: f32,
    seed: u64,
    octaves: Vec<CurlOctave>,
    half_extents: Vec3,
}

impl ParticleSimBoxSettings {
    pub fn particle_count(&self) -> usize {
        self.particle_count
    }

    pub fn set_particle_count(&mut self, particle_count: usize) {
        self.particle_count = particle_count;
    }

    pub fn particle_size(&self) -> f32 {
        self.particle_size
    }

    pub fn set_particle_size(&mut self, particle_size: f32) {
        self.particle_size = particle_size;
    }

    pub fn half_extents(&self) -> Vec3 {
        self.half_extents
    }

    pub fn set_half_extents(&mut self, half_extents: Vec3) {
        self.half_extents = half_extents;
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    pub fn set_seed(&mut self, seed: u64) {
        self.seed = seed;
    }

    pub fn base_wind(&self) -> Vec3 {
        self.base_wind
    }

    pub fn set_base_wind(&mut self, base_wind: Vec3) {
        self.base_wind = base_wind;
    }

    pub fn octaves(&self) -> &[CurlOctave] {
        &self.octaves
    }

    pub fn set_octaves(&mut self, octaves: Vec<CurlOctave>) {
        self.octaves = octaves;
    }

    pub fn response_time(&self) -> f32 {
        self.response_time
    }

    pub fn set_response_time(&mut self, response_time: f32) {
        self.response_time = response_time;
    }

    pub fn drag_linear(&self) -> f32 {
        self.drag_linear
    }

    pub fn set_drag_linear(&mut self, drag_linear: f32) {
        self.drag_linear = drag_linear;
    }

    pub fn gravity(&self) -> f32 {
        self.gravity
    }

    pub fn set_gravity(&mut self, gravity: f32) {
        self.gravity = gravity;
    }

    pub fn gust_amp(&self) -> f32 {
        self.gust_amp
    }

    pub fn set_gust_amp(&mut self, gust_amp: f32) {
        self.gust_amp = gust_amp;
    }

    pub fn gust_freq(&self) -> f32 {
        self.gust_freq
    }

    pub fn set_gust_freq(&mut self, gust_freq: f32) {
        self.gust_freq = gust_freq;
    }

    pub fn turbulence_amp(&self) -> f32 {
        self.turbulence_amp
    }

    pub fn set_turbulence_amp(&mut self, turbulence_amp: f32) {
        self.turbulence_amp = turbulence_amp;
    }

    pub fn set_time_scale(&mut self, time_scale: f32) {
        self.time_scale = time_scale;
    }

    pub fn time_scale(&self) -> f32 {
        self.time_scale
    }

    pub fn effective_dt(&self, raw_dt: f32) -> f32 {
        (raw_dt * self.time_scale).min(MAX_SIM_DT)
    }

    pub fn wind_field(&self, sim_time: f32) -> WindField {
        WindField::new(
            sim_time,
            self.base_wind,
            &self.octaves,
            self.gust_amp,
            self.gust_freq,
            self.turbulence_amp,
        )
    }

    pub fn dynamics(&self) -> ParticleDynamics {
        ParticleDynamics::new(self.response_time, self.gravity, self.drag_linear)
    }
}

impl Default for ParticleSimBoxSettings {
    fn default() -> Self {
        Self {
            particle_count: 2_000,
            particle_size: 0.1,
            response_time: 0.8,
            base_wind: Vec3::new(6.0, 0.6, 0.0),
            gravity: -4.8,
            drag_linear: 0.0,
            time_scale: 1.0,
            gust_amp: 0.8,
            gust_freq: 0.05,
            turbulence_amp: 1.0,
            seed: 12345,
            octaves: default_octaves().to_vec(),
            half_extents: Vec3::new(50.0, 20.0, 50.0),
        }
    }
}

#[derive(Debug, Clone)]
pub struct WindField {
    base: Vec3,
    octaves: Vec<OctaveSample>,
}

#[derive(Debug, Clone, Copy)]
struct OctaveSample {
    wave_number: f32,
    phase: f32,
    strength: f32,
}

impl WindField {
    fn new(
        sim_time: f32,
        base: Vec3,
        octaves: &[CurlOctave],
        gust_amp: f32,
        gust_freq: f32,
        turbulence_amp: f32,
    ) -> Self {
        let gust = gust_multiplier(gust_amp, gust_freq, sim_time);
        let strength_scale = turbulence_amp * gust;
        let octaves = octaves
            .iter()
            .map(|oct| OctaveSample {
                wave_number: oct.wave_number,
                phase: oct.angular_velocity * sim_time,
                strength: -oct.amplitude * oct.wave_number * strength_scale,
            })
            .collect();

        Self { base, octaves }
    }

    pub fn sample(&self, position: Vec3) -> Vec3 {
        let mut accum = Vec3::ZERO;
        for octave in &self.octaves {
            let cx = (octave.wave_number * position.x + octave.phase).cos();
            let cy = (octave.wave_number * position.y + octave.phase).cos();
            let cz = (octave.wave_number * position.z + octave.phase).cos();

            accum.x += octave.strength * cz;
            accum.y += octave.strength * 1.1 * cx;
            accum.z += octave.strength * 0.9 * cy;
        }

        self.base + accum
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ParticleDynamics {
    inv_response_time: f32,
    gravity: f32,
    drag_linear: f32,
}

impl ParticleDynamics {
    fn new(response_time: f32, gravity: f32, drag_linear: f32) -> Self {
        let inv_response_time = 1.0 / response_time.max(MIN_RESPONSE_TIME);
        Self {
            inv_response_time,
            gravity,
            drag_linear,
        }
    }

    pub fn acceleration(&self, velocity: Vec3, target_wind: Vec3) -> Vec3 {
        let mut acc = (target_wind - velocity) * self.inv_response_time;
        acc.y += self.gravity;
        acc -= velocity * self.drag_linear;
        acc
    }
}

pub(crate) fn wrap_at_extents(position: &mut Vec3, center: Vec3, half_extents: Vec3) {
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

fn gust_multiplier(amplitude: f32, frequency: f32, sim_time: f32) -> f32 {
    1.0 + amplitude * 0.5 * (1.0 + (2.0 * PI * frequency * sim_time).sin())
}

fn default_octaves() -> [CurlOctave; 2] {
    [
        CurlOctave::new(0.30, 0.6, 8.0),
        CurlOctave::new(0.75, 1.2, 4.0),
    ]
}
