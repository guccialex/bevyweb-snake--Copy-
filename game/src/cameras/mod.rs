use crate::single_file_plugins::{GameAction, GameInputState};
use crate::*;
use bevy::prelude::*;

mod broad_phase;
mod free_camera;
mod orbit_camera;

pub use broad_phase::BroadPhaseDisabling;

// ============================================================================
// CONFIGURATION
// ============================================================================

/// Camera behavior tunables - adjust these to change camera feel
pub mod config {
    pub const START_FOV_DEG: f32 = 55.0;
    pub const ZOOM_NEAR: f32 = 20.0;
    pub const ZOOM_FAR: f32 = 30.0;
    pub const MOBILE_FOCUS_Y_OFFSET: f32 = 2.5;
}

// ============================================================================
// RESOURCES & STATE
// ============================================================================

/// Runtime-configurable camera behavior settings.
#[derive(Resource)]
pub struct CameraSettings {
    /// Desired pivot point calculated each frame.
    pub camera_should_focus: Vec3,
    /// Distance the camera translation tries to maintain from focus.
    pub distance_to_keep: f32,
    /// Desired angle of the camera.
    pub camera_should_angle: Quat,
}

impl Default for CameraSettings {
    fn default() -> Self {
        Self {
            camera_should_focus: Vec3::from(RESET_FOCUS),
            distance_to_keep: config::ZOOM_NEAR,
            camera_should_angle: Quat::IDENTITY,
        }
    }
}

/// Camera mode state.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, States)]
pub enum CameraState {
    #[default]
    Follow,
    Free,
}

// ============================================================================
// PLUGIN REGISTRATION
// ============================================================================

/// Main camera plugin - registers all camera subsystems
pub fn camera_plugin(app: &mut App) {
    app.insert_resource(CameraSettings::default())
        .init_state::<CameraState>()
        .add_systems(Startup, setup_camera)
        .add_systems(Update, (toggle_camera_state, toggle_zoom))
        .add_systems(PostUpdate, update_camera_focus)
        .add_plugins((
            orbit_camera::orbit_camera_plugin,
            free_camera::free_camera_plugin,
            broad_phase::broad_phase_plugin,
        ));
}

// ============================================================================
// SETUP
// ============================================================================

/// Spawn the main 3D camera with initial transform and projection.
fn setup_camera(mut commands: Commands, mut camera_settings: ResMut<CameraSettings>) {
    camera_settings.camera_should_focus = Vec3::from(RESET_FOCUS);

    let starting_transform = Transform::from_xyz(0.0, 16.0 / 3.0, 0.0)
        .looking_at(camera_settings.camera_should_focus, Vec3::Y);

    camera_settings.camera_should_angle = starting_transform.rotation;

    commands.spawn((
        Camera3d {
            screen_space_specular_transmission_steps: 0,
            screen_space_specular_transmission_quality:
                bevy::camera::ScreenSpaceTransmissionQuality::Low,
            ..default()
        },
        Camera {
            order: 0,
            // target: image_handle.clone().into(),
            // clear_color: Color::WHITE.into(),
            ..default()
        },

        Projection::from(PerspectiveProjection {
            fov: config::START_FOV_DEG.to_radians(),
            ..default()
        }),
        starting_transform,
    ));




    commands.spawn((
        Camera2d,
        Camera {
            order: 100,
            ..default()
        },
    ));
}

// ============================================================================
// RUNTIME SYSTEMS
// ============================================================================

/// Switch camera state based on game mode.
fn toggle_camera_state(
    game_mode: Res<State<GameMode>>,
    camera_state: Res<State<CameraState>>,
    mut next: ResMut<NextState<CameraState>>,
) {
    let desired = match game_mode.get() {
        GameMode::Snake => CameraState::Follow,
        GameMode::Editing => CameraState::Free,
    };
    if camera_state.get() != &desired {
        next.set(desired);
    }
}

/// Toggle camera zoom distance between near and far presets.
fn toggle_zoom(input: Res<GameInputState>, mut camera_settings: ResMut<CameraSettings>) {
    if input.is_just_pressed(GameAction::ToggleZoom) {
        camera_settings.distance_to_keep =
            if is_near(camera_settings.distance_to_keep, config::ZOOM_NEAR) {
                config::ZOOM_FAR
            } else {
                config::ZOOM_NEAR
            };
    }
}

/// Recompute the camera's desired focus point based on current snake heads.
fn update_camera_focus(
    mut camera_settings: ResMut<CameraSettings>,
    snakes: Query<&Snake>,
    transforms: Query<&Transform>,
    device_mode: Res<DeviceMode>,
) {
    // Default to reset focus; will be overridden if any head is found.
    let mut focus = Vec3::from(RESET_FOCUS);

    for snake in &snakes {
        if let Some(&head) = snake.snake_chain.first() {
            if let Ok(head_tf) = transforms.get(head) {
                focus = head_tf.translation;
                break; // Focus on the first available head.
            }
        }
    }

    if matches!(*device_mode, DeviceMode::Mobile) {
        focus.y -= config::MOBILE_FOCUS_Y_OFFSET;
    }

    camera_settings.camera_should_focus = focus;
}

// ============================================================================
// UTILITIES
// ============================================================================

#[inline]
fn is_near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}
