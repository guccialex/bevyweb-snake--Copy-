#![allow(unused)]

use bevy::ecs::system::SystemState;
use bevy::prelude::*;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use bevy::ecs::entity_disabling::Disabled;
use bevy::light::{NotShadowCaster, NotShadowReceiver};

mod appearance;
pub use appearance::*;

mod cameras;
use cameras::BroadPhaseDisabling;

mod physics;
use physics::*;

mod scenes;
use scenes::*;

mod single_file_plugins;
use single_file_plugins::*;

mod snake;
use snake::*;

mod text_asset;
use text_asset::TextAsset;

mod utils;
use utils::AlphaCalculation;
pub use utils::Direction;
use utils::NarrowCell;

mod world_advancement_timer;
use world_advancement_timer::*;

pub use bevy::platform::collections::HashMap;
pub use bevy::platform::collections::HashSet;




mod game_state;
use game_state::*;


const RESET_FOCUS: [f32; 3] = [1.0, 0.0, 5.0];

#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug)]
pub enum DeviceMode {
    Desktop,
    Mobile,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, States)]
enum GameState {
    #[default]
    Playing,
    GameOver,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, States)]
enum GameMode {
    #[default]
    Snake,
    Editing,
}

#[derive(Resource, Deref, DerefMut)]
struct Random(StdRng);

#[derive(Component, Default)]
pub struct PlayerControlled;

// First
// PreUpdate
// StateTransition 1
// RunFixedMainLoop
// This will run FixedMain zero to many times, based on how much time has elapsed.
// Update
// PostUpdate
// Last

mod debug_prints;


mod text;
pub use text::*;

fn main() {
    let mut app = App::new();

    app.add_plugins((
        DefaultPlugins.set(AssetPlugin {
            meta_check: bevy::asset::AssetMetaCheck::Never, // don’t try /foo.bar.meta
            ..default()
        }),
        appearance::appearance_plugin,
        debug_prints::debug_plugin,
        cameras::camera_plugin,
        physics::moving_plugin,
        scenes::scene_editing_plugin::scene_editing_plugin,
        scenes::scene_plugin,
        single_file_plugins::single_file_plugins_plugin,
        snake::snake_plugin,
        text::text_plugin,
        text_asset::text_asset_plugin,
        world_advancement_timer::advancement_timer_plugin,
    ));

    app.insert_resource(Time::<Fixed>::from_hz(30.0))
        // .insert_resource(Msaa::Sample4)
        .insert_resource(DeviceMode::Desktop)
        .init_state::<GameState>()
        .init_state::<GameMode>()
        .add_systems(OnEnter(GameState::Playing), (main_setup, lighting_setup));

    app.run();
}



fn main_setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    let mut rng = StdRng::seed_from_u64(123);

    // spawn the snake
    commands.spawn((snake::Snake {
        erect_value: 3,
        unsupported_segments: 0,
        furthest_on_static_from_end: 0,
        snake_chain: Vec::new(),
    },));

    commands.insert_resource(Random(rng));
}



fn lighting_setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut send_stinger_settings: ResMut<SendStingersSettings>,
) {

    let full_lighting = true;

    if full_lighting {
        commands.spawn((
            DirectionalLight {
                illuminance: light_consts::lux::OVERCAST_DAY,
                shadows_enabled: true,
                ..default()
            },
            Transform {
                rotation: Quat::from_rotation_x(-std::f32::consts::PI / 2.),
                ..default()
            },
        ));

        commands.spawn((
            PointLight {
                intensity: 8_000_000_000.0,
                range: 10_000.0,
                shadows_enabled: true,
                color: Color::Srgba(Srgba::rgb(1.0, 0.95, 0.8)),
                ..default()
            },
            Transform::from_xyz(0.0, 250.0, 100.0),
        ));

        commands.insert_resource(AmbientLight {
            color: Color::WHITE,
            brightness: 300.0,
            ..default()
        });
    } else {
        commands.insert_resource(AmbientLight {
            color: Color::WHITE,
            brightness: 500.0,
            ..default()
        });
    }
}

