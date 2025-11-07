use bevy::ecs::entity_disabling::Disabled;
use bevy::prelude::*;
use std::collections::HashSet;

use crate::single_file_plugins::PositionCache;
use crate::*;

/// Maximum range (in narrow cells) for entities to be active around the player
const MAX_BROADPHASE_RANGE: i32 = 5;

/// Minimum Manhattan distance the player must move before recalculating disabled entities
const RECALCULATION_THRESHOLD: i32 = 4;

/// Automatically includes TrackPositionCache for spatial indexing.
#[derive(Component, Default, Debug)]
#[require(TrackPositionCache)]
pub struct BroadPhaseDisabling;

/// Tracks the player's last cell position to avoid unnecessary recalculations
#[derive(Resource, Default)]
struct BroadphaseState {
    previous_player_cell: Option<NarrowCell>,
}

pub(super) fn broad_phase_plugin(app: &mut App) {
    app.init_resource::<BroadphaseState>()
        .add_systems(First, update_entity_disabling);
}

fn update_entity_disabling(world: &mut World) {
    // Get player position
    let player_cell = {
        let mut player_q = world.query_filtered::<&GlobalTransform, With<PlayerControlled>>();
        let Ok(player_gtr) = player_q.single(world) else {
            return;
        };
        NarrowCell::from_position(player_gtr.translation())
    };

    // Check if we need to recalculate
    let should_recalculate = should_recalculate_disabling(world, player_cell);
    if !should_recalculate {
        return;
    }

    // Get entities within range using spatial index
    let closest_entities: HashSet<Entity> = world
        .resource::<PositionCache>()
        .get_n_closest_points(player_cell, MAX_BROADPHASE_RANGE)
        .into_iter()
        .collect();

    // Enable entities within range
    for entity in closest_entities.iter().copied() {
        if let Ok(mut ent) = world.get_entity_mut(entity) {
            ent.remove::<Disabled>();
        }
    }

    // Disable entities outside range
    let mut env_q = world.query_filtered::<Entity, With<BroadPhaseDisabling>>();
    let all_entities: Vec<Entity> = env_q.iter(world).collect();
    for entity in all_entities {
        if !closest_entities.contains(&entity) {
            if let Ok(mut ent) = world.get_entity_mut(entity) {
                ent.insert(Disabled);
            }
        }
    }

    // Update state
    world.resource_mut::<BroadphaseState>().previous_player_cell = Some(player_cell);
}

/// Determine if we should recalculate entity disabling.
fn should_recalculate_disabling(world: &mut World, player_cell: NarrowCell) -> bool {
    // Check if new entities were added
    let has_new_entities = {
        let mut q = world.query_filtered::<Entity, Added<BroadPhaseDisabling>>();
        q.iter(world).next().is_some()
    };

    if has_new_entities {
        return true;
    }

    // Check if player moved far enough
    let state = world.resource::<BroadphaseState>();
    match state.previous_player_cell {
        Some(prev_cell) => player_cell.get_manhattan_distance(&prev_cell) > RECALCULATION_THRESHOLD,
        None => true, // First time, always recalculate
    }
}
