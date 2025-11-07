use crate::*;
use bevy::prelude::*;

const CELL_STEP_Y: f32 = 1.0;

/// Adjusts movement intentions based on nearby obstacles and support.
/// - Climb up if the next cell is scalable and there is space above.
/// - Fall if unsupported and there is no floor below (current and next).
/// - Cancel the intention if the next cell is blocked.
/// Snake tails are ignored as blocking obstacles.
pub(super) fn edit_movement_intentions_according_to_relative_positions(
    mut commands: Commands,

    // Used to get the last item in the snake, so that snakes can be allowed to run into them.
    snakes: Query<&Snake>,

    snake_with_moving_intention: Query<(
        Entity,
        &Transform,
        &mut MovingIntention,
        Option<&SnakePart>,
    )>,

    // Things that aren't allowed to be intersected with. Excludes currently moving entities to avoid borrower conflicts.
    physical_obstacles: Query<
        (Entity, &Transform, Option<&Scalable>),
        (With<Physical>, Without<MovingIntention>),
    >,
) {
    // Get the entities which are the tails of the snakes.
    let snake_tails = utils::snakes_to_snake_tails(snakes);

    for (entity, current_transform, mut moving_intention, snake_part) in snake_with_moving_intention
    {
        let next_transform = moving_intention.apply_to_transform(current_transform);
        let next_below_transform = offset_y(&next_transform, -CELL_STEP_Y);
        let current_above = offset_y(current_transform, CELL_STEP_Y);
        let current_below = offset_y(current_transform, -CELL_STEP_Y);

        let supported_enough = snake_part
            .and_then(|sp| snakes.get(sp.0).ok())
            .map_or(false, |s| s.supported_enough());

        let mut next_blocked = false;
        let mut next_below_blocked = false;
        let mut next_has_scalable = false;
        let mut above_blocked = false;
        let mut below_blocked = false;

        for (obstacle_entity, obstacle_transform, scalable) in physical_obstacles.iter() {
            if snake_tails.contains(&obstacle_entity) {
                continue;
            }

            let same_next = crate::NarrowCell::are_transforms_in_the_same_cell(
                &next_transform,
                obstacle_transform,
            );
            let same_next_below = crate::NarrowCell::are_transforms_in_the_same_cell(
                &next_below_transform,
                obstacle_transform,
            );
            let same_above = crate::NarrowCell::are_transforms_in_the_same_cell(
                &current_above,
                obstacle_transform,
            );
            let same_below = crate::NarrowCell::are_transforms_in_the_same_cell(
                &current_below,
                obstacle_transform,
            );

            if same_next {
                next_blocked = true;
                if scalable.is_some() {
                    next_has_scalable = true;
                }
            }
            if same_next_below {
                next_below_blocked = true;
            }
            if same_above {
                above_blocked = true;
            }
            if same_below {
                below_blocked = true;
            }

            // Early exit if all conditions already determined.
            if next_blocked
                && next_below_blocked
                && next_has_scalable
                && above_blocked
                && below_blocked
            {
                break;
            }
        }

        if next_has_scalable && !above_blocked {
            moving_intention.0 = Direction::YPlus;
        } else if !below_blocked && !supported_enough && !next_below_blocked {
            // If there is no floor beneath you now, and you're not supported, and there's no floor beneath where you're going.
            moving_intention.0 = Direction::YMinus;
        } else if next_blocked {
            commands.entity(entity).remove::<MovingIntention>();
        }
    }
}

fn offset_y(transform: &Transform, dy: f32) -> Transform {
    let mut t = transform.clone();
    t.translation.y += dy;
    t
}
