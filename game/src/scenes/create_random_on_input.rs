use crate::*;
use bevy::prelude::*;
use rand::{rngs::StdRng, Rng, SeedableRng};

const GRID_MIN: i32 = -10;
const GRID_MAX: i32 = 10;
const GREEBLE_PROBABILITY: f64 = 0.05;

/// Spawns a random field of `Wall` markers on KeyZ press, jittered within unit cells.
fn create_random_scene_on_input(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    _existing_walls: Query<Entity, With<Wall>>,
) {
    if !keyboard.just_pressed(KeyCode::KeyZ) {
        return;
    }

    let mut rng = StdRng::from_os_rng();

    for z in GRID_MIN..GRID_MAX {
        for x in GRID_MIN..GRID_MAX {
            for y in GRID_MIN..GRID_MAX {
                if rng.random_bool(GREEBLE_PROBABILITY) {
                    let pos = Vec3::new(x as f32, y as f32, z as f32);

                    commands.spawn((Transform::from_translation(pos), Scalable, Wall));
                }
            }
        }
    }
}
