use super::*;
use crate::single_file_plugins::PositionCache;
use crate::*;
use bevy::ecs::entity_disabling::Disabled;
use bevy::prelude::*;

#[derive(Component)]
pub struct FloorUnderneath;

#[derive(Component)]
pub struct NonSnakeFloorUnderneath;

pub fn set_flag_floor_underneath_snakeparts(
    mut commands: Commands,

    cache: Res<PositionCache>,

    snake_parts: Query<(Entity, &Transform), With<SnakePart>>,

    is_environment: Query<(), (With<Physical>, Without<SnakePart>)>,

    is_snakepart: Query<(), With<SnakePart>>,
) {
    for (entity, gtr) in snake_parts.iter() {
        let below = gtr.translation + Vec3::NEG_Y;
        let below_cell = NarrowCell::from_position(below);
        let candidates = cache.get_entities_in_narrow_cell(below_cell);

        let mut has_env = false;
        let mut has_snake = false;
        for e in candidates {
            if !has_env && is_environment.get(e).is_ok() {
                has_env = true;
            }
            if !has_snake && is_snakepart.get(e).is_ok() {
                has_snake = true;
            }
            if has_env && has_snake {
                break;
            }
        }

        let mut ecmd = commands.entity(entity);
        ecmd.remove::<FloorUnderneath>();
        ecmd.remove::<NonSnakeFloorUnderneath>();
        if has_env || has_snake {
            ecmd.insert(FloorUnderneath);
        }
        if has_env {
            ecmd.insert(NonSnakeFloorUnderneath);
        }
    }
}
