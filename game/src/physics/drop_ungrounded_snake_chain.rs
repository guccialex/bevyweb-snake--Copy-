use bevy::ecs::entity_disabling::Disabled;
use bevy::prelude::*;
use std::collections::HashSet;

use super::Physical;
use crate::single_file_plugins::PositionCache;
use crate::snake::SnakePart;
use crate::NarrowCell;

/// Drop any snake parts that are not supported by static physicals directly beneath them.
pub fn drop_ungrounded_snake_chain(
    cache: Res<PositionCache>,
    mut param_set: ParamSet<(
        Query<(&GlobalTransform, &SnakePart)>,
        Query<(&mut Transform, &SnakePart)>,
    )>,
    // Consider only environment (non-snake) physicals that are not disabled.
    is_environment: Query<(), (With<Physical>, Without<SnakePart>)>,
) {
    let mut snakes_supported: HashSet<Entity> = HashSet::new();
    for (gtr, snake_part) in param_set.p0().iter() {
        let below = gtr.translation() + Vec3::NEG_Y;
        let below_cell = NarrowCell::from_position(below);
        let candidates = cache.get_entities_in_narrow_cell(below_cell);

        if candidates
            .into_iter()
            .any(|e| is_environment.get(e).is_ok())
        {
            snakes_supported.insert(snake_part.0);
        }
    }

    for (mut current_pos, snake_part) in param_set.p1().iter_mut() {
        if !snakes_supported.contains(&snake_part.0) {
            current_pos.translation.y -= 1.0;
        }
    }
}
