use crate::*;

/// Vertical offset (in cells) used to check if the next segment is directly above.
const VERTICAL_STEP: f32 = 1.0;

/// Update each snake's `unsupported_segments` by scanning from tail to head.
///
/// A segment is considered "supported" if:
/// - It has a floor directly underneath (`FloorUnderneath` present), or
/// - The following segment occupies the same cell as the current segment translated up by one cell.
///
/// The first supported segment's index (counted from the tail, tail = 0) becomes the
/// snake's `unsupported_segments`. If no segment is supported, the value is set to the
/// total number of segments.
pub(super) fn update_unsupported_segments(
    mut snakes: Query<&mut Snake>,
    snake_parts: Query<
        (
            &Transform,
            Option<&super::set_flag_floor_underneath_snakeparts::FloorUnderneath>,
        ),
        With<SnakePart>,
    >,
) {
    for mut snake in snakes.iter_mut() {
        let chain = snake.snake_chain.clone();
        let len = chain.len();

        // Default: everything is unsupported until we find support.
        snake.unsupported_segments = len;

        for i in 0..len {
            let entity = chain[i];

            if let Ok((cur_transform, floor_underneath)) = snake_parts.get(entity) {
                // Supported if there's floor underneath.
                if floor_underneath.is_some() {
                    snake.unsupported_segments = i;
                    break;
                }

                // Or supported if the next segment is one cell above current.
                if let Some(&next_entity) = chain.get(i + 1) {
                    if let Ok((next_transform, _)) = snake_parts.get(next_entity) {
                        let mut cur_above = cur_transform.clone();
                        cur_above.translation.y += VERTICAL_STEP;

                        if NarrowCell::are_transforms_in_the_same_cell(&next_transform, &cur_above)
                        {
                            snake.unsupported_segments = i;
                            break;
                        }
                    }
                }
            }
        }
    }
}
