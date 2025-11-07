use super::components::Snake;
use super::{EditSnakeLength, SnakeLengthUpdate};
use bevy::prelude::*;

/// Adds handy keybinds to debug the snake length in dev builds:
/// - U: Grow by 2
/// - I: Shrink by 1
pub fn snake_length_debugging_plugin(app: &mut App) {
    app.add_systems(Update, debug_snake_length);
}

fn debug_snake_length(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut event_writer: MessageWriter<EditSnakeLength>,
    query: Query<Entity, With<Snake>>,
) {
    for snake_entity in query.iter() {
        if keyboard_input.just_pressed(KeyCode::KeyU) {
            event_writer.write(EditSnakeLength(None, SnakeLengthUpdate::GrowBy(2)));
        }
        if keyboard_input.just_pressed(KeyCode::KeyI) {
            event_writer.write(EditSnakeLength(None, SnakeLengthUpdate::ShrinkBy(1)));
        }
    }
}
