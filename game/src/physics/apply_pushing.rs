use crate::*;
use bevy::prelude::*;
use std::collections::HashSet;

/// Apply pushing behavior: push overlapping objects/snake parts along with the pusher.
pub fn apply_pushing(
    snakes: Query<&Snake>,
    pushing: Query<(&Transform, &MovingIntention), With<Pushing>>,
    mut pushed: Query<
        (Entity, &mut Transform, Option<&SnakePart>),
        (With<Physical>, Without<Pushing>),
    >,
) {
    for (pushing_transform, pushing_moving_intention) in pushing.iter() {
        // If any part of a snake is pushed, push all parts of that snake together.
        let mut snakes_pushed: HashSet<Entity> = HashSet::new();

        // Push any non-snake physicals that overlap immediately; record snakes to push as a group.
        for (_entity, mut pushed_transform, snake_part) in pushed.iter_mut() {
            if !crate::NarrowCell::are_transforms_in_the_same_cell(
                pushing_transform,
                &pushed_transform,
            ) {
                continue;
            }

            if let Some(snake_part) = snake_part {
                snakes_pushed.insert(snake_part.0);
            } else {
                *pushed_transform = pushing_moving_intention.apply_to_transform(&pushed_transform);
            }
        }

        // Move all parts of any snake that had at least one overlapping part.
        if !snakes_pushed.is_empty() {
            for (_entity, mut pushed_transform, snake_part) in pushed.iter_mut() {
                if let Some(snake_part) = snake_part {
                    if snakes_pushed.contains(&snake_part.0) {
                        *pushed_transform =
                            pushing_moving_intention.apply_to_transform(&pushed_transform);
                    }
                }
            }
        }
    }
}
