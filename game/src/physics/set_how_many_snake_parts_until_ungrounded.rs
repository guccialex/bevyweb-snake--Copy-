use bevy::prelude::*;
use std::collections::HashMap;

use super::set_flag_floor_underneath_snakeparts::NonSnakeFloorUnderneath;
use crate::snake::{Snake, SnakePart};
use crate::StepsUntilSnakeUngroundedEvent;

/// Count from the tail how many segments until an ungrounded segment and emit an event.
pub fn set_how_many_snake_parts_until_ungrounded(
    snakes: Query<(Entity, &Snake)>,
    snake_parts: Query<(Entity, &SnakePart, Option<&NonSnakeFloorUnderneath>)>,
    mut event_writer: MessageWriter<StepsUntilSnakeUngroundedEvent>,
) {
    // part_entity -> has_floor_underneath
    let mut grounded_map: HashMap<Entity, bool> = HashMap::new();
    for (part_entity, _snake_part, floor_underneath) in snake_parts.iter() {
        grounded_map.insert(part_entity, floor_underneath.is_some());
    }

    for (snake_entity, snake) in snakes.iter() {
        let chain = &snake.snake_chain;
        let len = chain.len();
        if len == 0 {
            event_writer.write(StepsUntilSnakeUngroundedEvent(snake_entity, None));
            continue;
        }

        // Compute reverse index (tail = 0) for the furthest grounded part from the tail.
        let mut max_grounded_rev_idx = None;
        for (idx, part_entity) in chain.iter().enumerate() {
            let rev_idx = len.saturating_sub(1).saturating_sub(idx);
            if grounded_map.get(part_entity).copied().unwrap_or(false) {
                max_grounded_rev_idx = Some(rev_idx.max(max_grounded_rev_idx.unwrap_or(0)));
            }
        }

        // If the head (rev_idx == len - 1) is grounded, treat as None per original semantics.
        let max_grounded = match max_grounded_rev_idx {
            Some(x) if x + 1 == len => None,
            other => other,
        };

        event_writer.write(StepsUntilSnakeUngroundedEvent(snake_entity, max_grounded));
    }
}
