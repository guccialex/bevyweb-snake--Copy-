use crate::*;
use bevy::prelude::*;
use std::collections::VecDeque;

/// Schedule of timed movement intentions that will be applied to an entity over time.
///
/// Each entry counts down in ticks; when it reaches zero, the corresponding `MovingIntention`
/// is inserted on the entity and the entry is removed.
#[derive(Component, Default)]
pub struct MovementIntentionSchedule {
    entries: VecDeque<(i64, MovingIntention)>,
}

impl MovementIntentionSchedule {
    /// Default number of ticks to wait between repeated intentions.
    pub const DEFAULT_TICKS_PER_STEP: i64 = 50;

    /// Create a schedule that moves along +X for a fixed number of steps using the default timing.
    pub fn move_along(steps: usize) -> Self {
        Self::with_direction(steps, Direction::XPlus, Self::DEFAULT_TICKS_PER_STEP)
    }

    /// Create a schedule that repeats `direction` for `steps` times, each separated by `ticks_per_step`.
    fn with_direction(steps: usize, direction: Direction, ticks_per_step: i64) -> Self {
        let entries = std::iter::repeat((ticks_per_step, MovingIntention(direction)))
            .take(steps)
            .collect();
        Self { entries }
    }

    /// Returns true if there are no pending intentions.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// System: decrement counters and insert the next `MovingIntention` when ready.
pub(super) fn autonomous_movement_intention_system(
    mut commands: Commands,
    mut schedules: Query<(Entity, &mut MovementIntentionSchedule)>,
) {
    for (entity, mut schedule) in schedules.iter_mut() {
        if let Some((counter, _)) = schedule.entries.front_mut() {
            *counter -= 1;
            if *counter <= 0 {
                if let Some((_, intention)) = schedule.entries.pop_front() {
                    // Move the intention into the entity without cloning.
                    commands.entity(entity).insert(intention);
                }
            }
        }
    }
}
