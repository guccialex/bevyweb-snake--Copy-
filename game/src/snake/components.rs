use crate::physics::Physical;
use crate::*;
use bevy::prelude::*;

/// Snake aggregate containing chain and support state.
/// - `erect_value`: maximum unsupported segments allowed before collapse
/// - `unsupported_segments`: current number of unsupported segments from the head
/// - `furthest_on_static_from_end`: highest index from the tail that is grounded/static
/// - `snake_chain`: ordered list (head first) of all segment entities belonging to this snake
#[derive(Component, Debug)]
pub struct Snake {
    pub erect_value: usize,
    pub unsupported_segments: usize,
    pub furthest_on_static_from_end: usize,
    pub snake_chain: Vec<Entity>,
}

impl Snake {
    /// Whether the snake has enough support to not collapse.
    #[inline]
    pub fn supported_enough(&self) -> bool {
        self.unsupported_segments < self.erect_value
    }

    /// Remaining unsupported segments allowed before collapse (negative if already over limit).
    #[inline]
    pub fn until_collapse(&self) -> i32 {
        self.erect_value as i32 - self.unsupported_segments as i32
    }

    /// Current length of the chain.
    #[inline]
    pub fn len(&self) -> usize {
        self.snake_chain.len()
    }

    /// Whether the chain is empty.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.snake_chain.is_empty()
    }
}

/// Marker for a snake segment entity; stores the owning snake entity.
/// Requires `Physical` so physics systems can reason about it.
#[derive(Component)]
#[require(Physical)]
pub struct SnakePart(pub Entity);

/// Intent to move in a direction this frame.
/// Presence of this component implies position update of the entity.
#[derive(Component, Debug, Clone)]
pub struct MovingIntention(pub crate::Direction);

impl MovingIntention {
    /// Apply intention to a transform, creating an updated transform.
    #[inline]
    pub fn apply_to_transform(&self, transform: &Transform) -> Transform {
        Transform {
            translation: transform.translation + self.0.to_vec3(),
            rotation: transform.rotation,
            scale: transform.scale,
        }
    }
}
