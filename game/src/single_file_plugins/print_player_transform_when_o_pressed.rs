use crate::*;
use bevy::prelude::*;

/// Plugin that prints the transform of the player-controlled entity when the "O" key is pressed.
pub fn print_player_transform_when_o_pressed_plugin(app: &mut App) {
    app.add_systems(Update, print_player_transform_when_o_pressed);
}

fn print_player_transform_when_o_pressed(
    keys: Res<ButtonInput<KeyCode>>,
    player_q: Query<&GlobalTransform, With<PlayerControlled>>,
) {
    if !keys.just_pressed(KeyCode::KeyO) {
        return;
    }

    match player_q.single() {
        Ok(gt) => {
            let t = gt.compute_transform();
            info!(
                "Player Transform - translation: ({:.3}, {:.3}, {:.3}), rotation: {:?}, scale: ({:.3}, {:.3}, {:.3})",
                t.translation.x, t.translation.y, t.translation.z,
                t.rotation,
                t.scale.x, t.scale.y, t.scale.z
            );
        }
        Err(_) => {
            info!("PlayerControlled entity not found when pressing 'O'.");
        }
    }
}
