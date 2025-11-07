use bevy::prelude::*;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use crate::physics::Wall;

/// Marker so a wall is only jiggled once.
#[derive(Component, Default, Clone, Copy)]
pub struct Jiggled;

/// Plugin that offsets each non-jiggled wall's translation by a small random amount, once.
pub fn jiggle_wall_position_plugin(app: &mut App) {
    app.add_systems(First, jiggle_new_walls_once);
}

/// For each wall without `Jiggled`, randomly offset its position by ±0.1 on each axis,
/// then mark it with `Jiggled` so it won't be processed again.
fn jiggle_new_walls_once(
    mut commands: Commands,
    mut q: Query<(Entity, &mut Transform), (With<Wall>, Without<Jiggled>)>,
) {
    let mut rng = StdRng::seed_from_u64(123);
    const MAX_OFFSET: f32 = 0.02;

    for (e, mut transform) in q.iter_mut() {
        let dx = rng.random_range(-MAX_OFFSET..=MAX_OFFSET);
        let dy = rng.random_range(-MAX_OFFSET..=MAX_OFFSET);
        let dz = rng.random_range(-MAX_OFFSET..=MAX_OFFSET);
        transform.translation += Vec3::new(dx, dy, dz);

        commands.entity(e).insert(Jiggled);
    }
}
