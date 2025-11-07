use super::components::{Snake, SnakePart};
use crate::*;
use bevy::prelude::*;

//if the entity is none, its an update for all player controlled snakes
#[derive(Message, Clone)]
pub struct EditSnakeLength(pub Option<Entity>, pub SnakeLengthUpdate);

#[derive(Debug, Clone, Copy)]
pub enum SnakeLengthUpdate {
    GrowBy(u32),
    ShrinkBy(u32),
    SetTo(u32),
}

// Helper to spawn a single snake segment for the given snake
fn spawn_snake_segment(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    snake_entity: Entity,
) {
    commands.spawn((
        Transform {
            translation: Vec3::new(0.0, -100.0, 0.0),
            rotation: Quat::from_rotation_y(-std::f32::consts::PI / 2.0),
            scale: Vec3::splat(1.0),
            ..default()
        },
        Mesh3d(meshes.add(Cuboid::new(0.7, 0.7, 0.7))),
        MeshMaterial3d(materials.add(Color::srgb(0.7, 0.7, 0.7))),
        SnakePart(snake_entity),
    ));
}

fn handle_snake_length_events(
    mut event_reader: MessageReader<EditSnakeLength>,
    mut commands: Commands,
    player_snakes: Query<(Entity, &SnakePart), With<PlayerControlled>>,
    mut snake_query: Query<&mut Snake>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for event in event_reader.read() {
        let mut snake_entity = event.0;

        for (entity, snake_part) in player_snakes {
            let parent_snake = snake_part.0;
            snake_entity = Some(parent_snake);
        }

        let snake_entity = snake_entity.unwrap();

        if let Ok(mut snake) = snake_query.get_mut(snake_entity) {
            match &event.1 {
                SnakeLengthUpdate::GrowBy(amount) => {
                    for _ in 0..*amount {
                        spawn_snake_segment(
                            &mut commands,
                            &mut meshes,
                            &mut materials,
                            snake_entity,
                        );
                    }
                }
                SnakeLengthUpdate::ShrinkBy(amount) => {
                    for _ in 0..*amount {
                        if snake.snake_chain.len() > 1 {
                            if let Some(last_segment) = snake.snake_chain.pop() {
                                commands.entity(last_segment).despawn();
                            }
                        }
                    }
                }
                SnakeLengthUpdate::SetTo(amount) => {
                    let current_length = snake.snake_chain.len() as u32;
                    if *amount > current_length {
                        for _ in 0..(*amount - current_length) {
                            spawn_snake_segment(
                                &mut commands,
                                &mut meshes,
                                &mut materials,
                                snake_entity,
                            );
                        }
                    } else {
                        for _ in 0..(current_length - *amount) {
                            if let Some(last_segment) = snake.snake_chain.pop() {
                                commands.entity(last_segment).despawn();
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Spawn a new follower segment at the tail whenever the snake eats fruit.
fn add_snake_part_when_fruit_eaten(
    mut event_reader: MessageReader<SnakeEatingFruitEvent>,
    mut event_writer: MessageWriter<EditSnakeLength>,
) {
    for event in event_reader.read() {
        event_writer.write(EditSnakeLength(
            Some(event.snake),
            SnakeLengthUpdate::GrowBy(1),
        ));
    }
}

pub fn snake_length_plugin(app: &mut App) {
    app.add_message::<EditSnakeLength>().add_systems(
        PreUpdate,
        (handle_snake_length_events, add_snake_part_when_fruit_eaten),
    );
}
