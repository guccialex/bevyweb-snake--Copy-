use crate::*;
use bevy::prelude::*;

mod audio;
mod billboard;
mod checkpointing;
mod colliders;
mod message_events;
mod delete_entities_overlapping_with;
mod demon;
mod fixed_hfov;
mod fog;
mod fruit;
mod game_input;
mod jiggle_wall_position;
mod options_menu;
mod particle_sim;
mod physical_mesh;
mod position_cache;
mod print_player_transform_when_o_pressed;
mod speed_up;
mod step_countdown;
mod steps_until_ungrounded_display;
mod stingers;

pub use colliders::{Collider, ContactEventFilter, ContactEventType, TriggerMessageOnContactEvent};
pub use checkpointing::{CurrentCheckpoint, RespawnMessage, UpdateCheckpointMessage};
pub use message_events::*;
pub use delete_entities_overlapping_with::DeleteEntitiesOverlappingWith;
pub use demon::{Demon, DemonManager};
pub use fog::FogActive;
pub use fruit::{Fruit, FruitEaten, FruitSpawner, RespawnFruit, SnakeEatingFruitEvent};
pub use game_input::{GameAction, GameInputState, UpdateKeyRepeatRate};
pub use jiggle_wall_position::Jiggled;
pub use particle_sim::{particle_sim_plugin, ParticleSimulationState};
pub use physical_mesh::PhysicalMesh;
pub use position_cache::{PositionCache, TrackPositionCache};
pub use step_countdown::StepsUntilDespawn;
pub use steps_until_ungrounded_display::StepsUntilSnakeUngroundedEvent;
pub use stingers::SendStingersSettings;


pub fn single_file_plugins_plugin(app: &mut App) {
    app.add_plugins(audio::audio_plugin)
        .add_plugins(billboard::billboard_plugin)
        .add_plugins(checkpointing::checkpointing_plugin)
        .add_plugins(delete_entities_overlapping_with::delete_entities_overlapping_with_plugin)
        .add_plugins(fixed_hfov::fixed_hfov_plugin)
        .add_plugins(fruit::fruit_plugin)
        .add_plugins(game_input::game_input_plugin)
        //.add_plugins(jiggle_wall_position::jiggle_wall_position_plugin)
        .add_plugins(colliders::colliders_plugin)
        .add_plugins(demon::demon_plugin)
        .add_plugins(fog::fog_plugin)
        .add_plugins(options_menu::options_menu_plugin)
        .add_plugins(particle_sim::particle_sim_plugin)
        .add_plugins(position_cache::position_cache_plugin)
        .add_plugins(physical_mesh::physical_mesh_plugin)
        .add_plugins(
            print_player_transform_when_o_pressed::print_player_transform_when_o_pressed_plugin,
        )
        .add_plugins(message_events::message_events_plugin)
        //.add_plugins(signpost::signpost_plugin)
        .add_plugins(speed_up::speed_up_plugin)
        .add_plugins(step_countdown::step_countdown_plugin)
        .add_plugins(steps_until_ungrounded_display::steps_until_ungrounded_display_plugin)
        .add_plugins(stingers::stingers_plugin);
}

// First
// PreUpdate
// StateTransition 1
// RunFixedMainLoop
// This will run FixedMain zero to many times, based on how much time has elapsed.
// Update
// PostUpdate
// Last
