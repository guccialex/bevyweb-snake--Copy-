use bevy::prelude::*;
use bevy::reflect::Reflect;
use std::collections::{HashMap, HashSet};

use crate::snake::{MovingIntention, Snake, SnakePart};

mod set_flag_floor_underneath_snakeparts;
use set_flag_floor_underneath_snakeparts::set_flag_floor_underneath_snakeparts;

mod movement_input;

mod set_number_of_unsupported_segments;
use set_number_of_unsupported_segments::update_unsupported_segments;

mod edit_movement_intentions;
use edit_movement_intentions::edit_movement_intentions_according_to_relative_positions;

mod autonomous_movement_intention;
pub use autonomous_movement_intention::MovementIntentionSchedule;

mod drop_ungrounded_snake_chain;
mod rotate_to_face_moving_intention;
mod set_how_many_snake_parts_until_ungrounded;

use autonomous_movement_intention::autonomous_movement_intention_system;
use drop_ungrounded_snake_chain::drop_ungrounded_snake_chain;
use rotate_to_face_moving_intention::rotate_to_face_moving_intention;
use set_how_many_snake_parts_until_ungrounded::set_how_many_snake_parts_until_ungrounded;

mod apply_pushing;
use apply_pushing::apply_pushing;

use crate::*;

/// Marker for physical objects that can collide/push.
#[derive(Component, Default, Reflect)]
#[require(TrackPositionCache)]
#[reflect(Component)]
pub struct Physical;

/// Marker for objects that may be scaled by gameplay.
#[derive(Component, Default, Reflect)]
#[require(Physical)]
#[reflect(Component)]
pub struct Scalable;

//flag that informs that this can be disabled at a distance
#[derive(Component, Default, Reflect)]
#[reflect(Component)]
#[require(BroadPhaseDisabling)]
pub struct PartOfEnvironment;

//flag that informs... appearance?
#[derive(Component, Default, Reflect)]
#[require(Physical, PartOfEnvironment)]
#[reflect(Component)]
pub struct Wall;

/// Marker for objects that push others when they move.
#[derive(Component, Default)]
#[require(Physical)]
pub struct Pushing;

/// For any snake that moved, make following parts adopt the prior part's transform.
fn advance_following(
    snakes: Query<&Snake>,
    mut param_set: ParamSet<(
        // Any snake part with a movement intention means that snake is updating this tick.
        Query<&SnakePart, With<MovingIntention>>,
        // Snapshot of current transforms for all snake parts.
        Query<(Entity, &Transform), With<SnakePart>>,
        // All snake parts we may update.
        Query<(Entity, &SnakePart, &mut Transform)>,
    )>,
) {
    // Determine which snakes are updating.
    let mut snakes_updating: HashSet<Entity> = HashSet::new();
    for snake_part in param_set.p0().iter() {
        snakes_updating.insert(snake_part.0);
    }

    // Build quick lookup: entity -> (translation, rotation) at the start of this tick.
    let entities_to_pose: HashMap<Entity, (Vec3, Quat)> = param_set
        .p1()
        .iter()
        .map(|(e, t)| (e, (t.translation, t.rotation)))
        .collect();

    for (cur_part_entity, snake_part, mut transform) in param_set.p2().iter_mut() {
        if !snakes_updating.contains(&snake_part.0) {
            continue;
        }

        // Get the snake that this part belongs to.
        let Ok(snake) = snakes.get(snake_part.0) else {
            continue;
        };

        // Find this part's index in the chain and copy the previous part's pose.
        if let Some(index) = snake.snake_chain.iter().position(|&e| e == cur_part_entity) {
            if index > 0 {
                if let Some(&(prev_translation, prev_rotation)) =
                    entities_to_pose.get(&snake.snake_chain[index - 1])
                {
                    transform.translation = prev_translation;
                    transform.rotation = prev_rotation;
                }
            }
        }
    }
}

/// Apply movement intentions to transforms.
fn apply_moving_intention_transforms(mut query: Query<(&mut Transform, &MovingIntention)>) {
    for (mut transform, moving_intention) in query.iter_mut() {
        *transform = moving_intention.apply_to_transform(&transform);
    }
}

/// Systems for movement and basic physics.
pub fn moving_plugin(app: &mut App) {
    app.add_plugins(movement_input::movement_input_plugin)
        .add_systems(
            Update,
            ((
                set_flag_floor_underneath_snakeparts,
                update_unsupported_segments,
                set_how_many_snake_parts_until_ungrounded,
                edit_movement_intentions_according_to_relative_positions,
                autonomous_movement_intention_system,
                advance_following,
                apply_moving_intention_transforms,
                apply_pushing,
                rotate_to_face_moving_intention,
                drop_ungrounded_snake_chain,
            )
                .chain(),),
        );
}
