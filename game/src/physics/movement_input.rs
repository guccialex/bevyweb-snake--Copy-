use super::*;

use crate::snake::MovingIntention;
use crate::*;

use std::collections::VecDeque;

fn dir_to_cardinal(v: Dir3) -> Direction {
    // Choose the dominant horizontal axis; Y is ignored for movement.
    let v = *v;
    if v.x.abs() > v.z.abs() {
        if v.x > 0.0 {
            Direction::XPlus
        } else {
            Direction::XMinus
        }
    } else if v.z > 0.0 {
        Direction::ZPlus
    } else {
        Direction::ZMinus
    }
}

fn direction_for_action(action: GameAction, camera: &Transform) -> Option<Direction> {
    match action {
        GameAction::Up => Some(dir_to_cardinal(camera.forward())),
        GameAction::Down => Some(dir_to_cardinal(-camera.forward())),
        GameAction::Left => Some(dir_to_cardinal(-camera.right())),
        GameAction::Right => Some(dir_to_cardinal(camera.right())),
        _ => None,
    }
}

#[derive(Resource, Default)]
struct DirectionQueue {
    entries: VecDeque<QueuedDirection>,
}

#[derive(Clone, Copy)]
struct QueuedDirection {
    direction: Direction,
    ttl: u8,
}

impl DirectionQueue {
    // Entries live for the current frame plus three more frames.
    const MAX_TTL: u8 = 4;

    fn advance_frame(&mut self) {
        for entry in self.entries.iter_mut() {
            if entry.ttl > 0 {
                entry.ttl -= 1;
            }
        }
        while matches!(self.entries.front(), Some(entry) if entry.ttl == 0) {
            self.entries.pop_front();
        }
    }

    fn push(&mut self, direction: Direction) {
        self.entries.push_back(QueuedDirection {
            direction,
            ttl: Self::MAX_TTL,
        });
    }

    fn pop(&mut self) -> Option<Direction> {
        self.entries.pop_front().map(|entry| entry.direction)
    }

    fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Read movement input (mapped via GameInputState) with key-repeat (handled by GameInputState)
/// and assign a MovingIntention to all snake heads, oriented relative to the camera.
fn add_snakehead_movement_intention(
    mut commands: Commands,
    game_input: Res<GameInputState>,
    mut direction_queue: ResMut<DirectionQueue>,
    snakes: Query<&Snake>,
    camera_q: Query<&Transform, With<Camera3d>>,
) {
    direction_queue.advance_frame();

    let camera_transform = match camera_q.single() {
        Ok(c) => c,
        Err(_) => return,
    };

    for action in game_input.iter_just_pressed_actions() {
        if let Some(direction) = direction_for_action(action, camera_transform) {
            direction_queue.push(direction);
        }
    }

    if direction_queue.is_empty() {
        return;
    }

    let snake_heads = crate::utils::snakes_to_snake_heads(snakes);
    if snake_heads.is_empty() {
        return;
    }

    if let Some(direction) = direction_queue.pop() {
        for entity in snake_heads {
            commands.entity(entity).insert(MovingIntention(direction));
        }
    }
}

/// Remove all MovingIntention components at the end of the frame.
fn remove_moving_intention(mut commands: Commands, query: Query<Entity, With<MovingIntention>>) {
    for entity in &query {
        commands.entity(entity).remove::<MovingIntention>();
    }
}

pub fn movement_input_plugin(app: &mut App) {
    app.init_resource::<DirectionQueue>()
        .add_systems(
            PreUpdate,
            add_snakehead_movement_intention.run_if(in_state(crate::GameMode::Snake)),
        )
        .add_systems(
            PostUpdate,
            remove_moving_intention.run_if(in_state(crate::GameMode::Snake)),
        );
}
