use crate::PlayerControlled;
use bevy::prelude::*;
use rand::{Rng, SeedableRng};

mod particle;
mod particle_algorithms;

use crate::utils::OwnedByRelationship;
use particle::{init_particle_assets, LinearVelocity, Particle, ParticleAssets, WindCache};
use particle_algorithms::ParticleSimBoxSettings;

/// Public control surface for the particle simulation plugin.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ParticleSimulationState {
    #[default]
    None,
    Snow(usize),
}

#[derive(Component)]
struct ParticleBox {
    settings: ParticleSimBoxSettings,
    sim_time: f32,
}

impl ParticleBox {
    fn new(settings: ParticleSimBoxSettings) -> Self {
        Self {
            settings,
            sim_time: 0.0,
        }
    }
}

pub fn particle_sim_plugin(app: &mut App) {
    app.init_resource::<ParticleSimulationState>()
        .add_systems(Startup, init_particle_assets.before(test_startup))
        .add_systems(Startup, test_startup)
        .add_systems(Startup, spawn_particle_box)
        .add_systems(Update, (follow_player, maintain_particles).chain());
}

fn spawn_particle_box(mut commands: Commands) {
    let mut settings = ParticleSimBoxSettings::default();
    settings.set_particle_count(0);
    commands.spawn((ParticleBox::new(settings)));
}

fn test_startup(mut state: ResMut<ParticleSimulationState>) {
    *state = ParticleSimulationState::Snow(100);
}

fn maintain_particles(
    mut commands: Commands,
    time: Res<Time>,
    state: Res<ParticleSimulationState>,
    assets: Res<ParticleAssets>,
    mut box_q: Query<(Entity, &mut ParticleBox, &Transform), Without<Particle>>,
    mut particle_q: Query<
        (
            Entity,
            &mut Transform,
            &mut LinearVelocity,
            &mut WindCache,
            &OwnedByRelationship,
        ),
        With<Particle>,
    >,
) {
    let Ok((box_entity, mut pb, transform)) = box_q.single_mut() else {
        return;
    };

    let desired_count = match *state {
        ParticleSimulationState::None => 0,
        ParticleSimulationState::Snow(count) => count,
    };

    let state_changed = state.is_changed();
    if state_changed {
        let mut to_despawn = Vec::new();
        for (entity, _, _, _, owned) in particle_q.iter_mut() {
            if owned.target == box_entity {
                to_despawn.push(entity);
            }
        }
        for entity in to_despawn {
            commands.entity(entity).despawn();
        }
        pb.sim_time = 0.0;
    }

    if pb.settings.particle_count() != desired_count {
        pb.settings.set_particle_count(desired_count);
    }

    if desired_count == 0 {
        return;
    }

    let center = transform.translation;
    let dt = pb.settings.effective_dt(time.delta_secs());
    let field = pb.settings.wind_field(pb.sim_time);
    let dynamics = pb.settings.dynamics();
    const WIND_UPDATE_STRIDE: u32 = 3;
    let smooth = 0.25f32;

    let mut stepped = 0;

    for (_, mut transform, mut linear_velocity, mut wind_cache, owned) in particle_q.iter_mut() {
        if owned.target != box_entity {
            continue;
        }

        let pos = &mut transform.translation;
        let vel = &mut linear_velocity.0;

        let hash = ((pos.x as i32).wrapping_mul(73856093)
            ^ (pos.y as i32).wrapping_mul(19349663)
            ^ (pos.z as i32).wrapping_mul(83492791)) as u32;
        let should_refresh = (hash + pb.sim_time.to_bits() as u32) % WIND_UPDATE_STRIDE == 0;

        let target_wind = if should_refresh {
            let wind = field.sample(*pos);
            wind_cache.0 = wind_cache.0.lerp(wind, smooth);
            wind_cache.0
        } else {
            wind_cache.0
        };

        let acc = dynamics.acceleration(*vel, target_wind);

        *vel += acc * dt;
        *pos += *vel * dt;

        particle_algorithms::wrap_at_extents(pos, center, pb.settings.half_extents());
        stepped += 1;
    }

    if stepped == 0 {
        reseed_box_entities(&mut commands, box_entity, &mut pb, &assets, center);
        return;
    }

    pb.sim_time += dt;
}

fn reseed_box_entities(
    commands: &mut Commands,
    pb_entity: Entity,
    pb: &mut ParticleBox,
    assets: &ParticleAssets,
    center: Vec3,
) {
    let count = pb.settings.particle_count();
    if count == 0 {
        return;
    }

    let mut rng = rand::rngs::StdRng::seed_from_u64(pb.settings.seed());
    let mut batch = Vec::with_capacity(count);

    let half_extents = pb.settings.half_extents();
    let base_wind = pb.settings.base_wind();
    let particle_size = pb.settings.particle_size();

    for _ in 0..count {
        let local = Vec3::new(
            rng.random_range(-half_extents.x..half_extents.x),
            rng.random_range(-half_extents.y..half_extents.y),
            rng.random_range(-half_extents.z..half_extents.z),
        );

        batch.push((
            Particle,
            LinearVelocity(Vec3::ZERO),
            OwnedByRelationship { target: pb_entity },
            Transform {
                translation: center + local,
                rotation: Quat::IDENTITY,
                scale: Vec3::splat(particle_size),
            },
            WindCache(base_wind),
            Mesh3d(assets.mesh.clone()),
            MeshMaterial3d(assets.material.clone()),
        ));
    }

    commands.spawn_batch(batch);
}

fn follow_player(
    player_q: Query<&GlobalTransform, With<PlayerControlled>>,
    mut box_q: Query<&mut Transform, (With<ParticleBox>, Without<PlayerControlled>)>,
) {
    let Ok(player_gt) = player_q.single() else {
        return;
    };
    let player_pos = player_gt.translation();

    for mut transform in &mut box_q {
        transform.translation = player_pos + Vec3::Y * 4.0;
    }
}
