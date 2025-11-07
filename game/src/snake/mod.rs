use crate::*;
use bevy::prelude::*;

// Internal modules
pub mod appearance;
pub mod components;
pub mod debug;
pub mod length;

// Re-export public API
pub use components::{MovingIntention, Snake, SnakePart};
pub use length::{snake_length_plugin, EditSnakeLength, SnakeLengthUpdate};

// Back-compat alias so existing imports using snake::update_length::* keep working
pub use self::length as update_length;

/// Append newly added snake parts to their owning snake's chain once on spawn.
/// This replaces the previous per-frame O(n) scan.
fn on_added_snake_part(
    mut snakes: Query<&mut Snake>,
    newly_added: Query<(Entity, &SnakePart), Added<SnakePart>>,
) {
    for (entity, snake_part) in newly_added.iter() {
        if let Ok(mut snake) = snakes.get_mut(snake_part.0) {
            if !snake.snake_chain.contains(&entity) {
                snake.snake_chain.push(entity);
            }
        }
    }
}

/// Spawn a new first segment for a newly added snake if it doesn't already have one.
/// The spawned segment is the "head" (index 0).
fn create_first_section_for_added_snakes(
    new_snake: Query<Entity, Added<Snake>>,
    asset_server: Res<AssetServer>,
    mut commands: Commands,
) {
    for entity in new_snake.iter() {
        let cell_scene =
            asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/snake_white.glb"));

        commands.spawn((
            Transform {
                translation: Vec3::new(0.0, 2.0, 0.0),
                rotation: Quat::from_rotation_y(-std::f32::consts::PI / 2.0),
                scale: Vec3::splat(0.5),
                ..default()
            },
            SceneRoot(cell_scene),
            SnakePart(entity),
            PlayerControlled,
        ));
    }
}

/// Add Scalable to snake parts after the first two segments.
fn add_scalable_to_snake_parts(
    mut commands: Commands,
    snakes: Query<&Snake>,
    snake_parts: Query<(Entity, &SnakePart), Without<Scalable>>,
) {
    for snake in snakes.iter() {
        for snake_part in snake.snake_chain.iter().skip(2) {
            if let Ok((entity, _)) = snake_parts.get(*snake_part) {
                commands.entity(entity).insert(Scalable);
            }
        }
    }
}

pub fn snake_plugin(app: &mut App) {
    app.add_plugins((
        length::snake_length_plugin,
        debug::snake_length_debugging_plugin,
    ))
    .add_systems(
        Update,
        (
            on_added_snake_part,
            (
                appearance::shade_snake_head_by_support_until_collapse,
                appearance::shade_snake_chain_by_position,
                create_first_section_for_added_snakes,
                add_scalable_to_snake_parts,
            )
                .after(on_added_snake_part),
        ),
    );
}
