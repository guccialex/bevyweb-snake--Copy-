use bevy::input::mouse::{AccumulatedMouseMotion, MouseScrollUnit, MouseWheel};
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, PrimaryWindow};

use crate::cameras::CameraState;

// ============================================================================
// CONFIGURATION
// ============================================================================

const DEFAULT_MOVE_SPEED: f32 = 8.0;
const DEFAULT_MOUSE_SENSITIVITY: f32 = 0.002;
const DEFAULT_FAST_MULTIPLIER: f32 = 1.5;
const PITCH_LIMIT: f32 = 1.5533; // ~±89°
const SCROLL_SPEED_MULTIPLIER: f32 = 0.02;
const PIXEL_SCROLL_SENSITIVITY: f32 = 0.05;

// ============================================================================
// RESOURCES
// ============================================================================

/// Runtime configuration for the free camera.
#[derive(Resource)]
pub struct FreeCam {
    pub yaw: f32,
    pub pitch: f32,
    pub speed: f32,
    pub sensitivity: f32,
    pub fast_multiplier: f32,
}

impl Default for FreeCam {
    fn default() -> Self {
        Self {
            yaw: 0.0,
            pitch: 0.0,
            speed: DEFAULT_MOVE_SPEED,
            sensitivity: DEFAULT_MOUSE_SENSITIVITY,
            fast_multiplier: DEFAULT_FAST_MULTIPLIER,
        }
    }
}

// ============================================================================
// PLUGIN
// ============================================================================

/// Plugin enabling WASD + mouse-look free camera in CameraState::Free mode.
pub(super) fn free_camera_plugin(app: &mut App) {
    app.init_resource::<FreeCam>()
        .add_systems(OnEnter(CameraState::Free), (init_orientation, grab_cursor))
        .add_systems(OnExit(CameraState::Free), release_cursor)
        .add_systems(
            Update,
            (mouse_look, keyboard_movement).run_if(in_state(CameraState::Free)),
        );
}

// ============================================================================
// STATE TRANSITION SYSTEMS
// ============================================================================

/// Initialize yaw/pitch from current camera rotation to avoid jump when entering free mode.
fn init_orientation(mut free: ResMut<FreeCam>, cam_q: Query<&Transform, With<Camera3d>>) {
    if let Ok(transform) = cam_q.single() {
        let (yaw, pitch, _roll) = transform.rotation.to_euler(EulerRot::YXZ);
        free.yaw = yaw;
        free.pitch = pitch.clamp(-PITCH_LIMIT, PITCH_LIMIT);
    }
}

/// Lock and hide cursor when entering free camera mode.
fn grab_cursor(
    mut windows: Query<(&mut Window, &mut bevy::window::CursorOptions), With<PrimaryWindow>>,
) {
    if let Ok((mut _window, mut cursor_options)) = windows.single_mut() {
        cursor_options.grab_mode = CursorGrabMode::Locked;
        cursor_options.visible = false;
    }
}

/// Release and show cursor when exiting free camera mode.
fn release_cursor(
    mut windows: Query<(&mut Window, &mut bevy::window::CursorOptions), With<PrimaryWindow>>,
) {
    if let Ok((mut _window, mut cursor_options)) = windows.single_mut() {
        cursor_options.grab_mode = CursorGrabMode::None;
        cursor_options.visible = true;
    }
}

// ============================================================================
// INPUT SYSTEMS
// ============================================================================

/// Handle mouse movement for camera look (yaw/pitch).
fn mouse_look(
    mut cam_q: Query<&mut Transform, With<Camera3d>>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    mut free: ResMut<FreeCam>,
) {
    let delta = mouse_motion.delta;
    if delta == Vec2::ZERO {
        return;
    }

    free.yaw -= delta.x * free.sensitivity;
    free.pitch -= delta.y * free.sensitivity;
    free.pitch = free.pitch.clamp(-PITCH_LIMIT, PITCH_LIMIT);

    if let Ok(mut transform) = cam_q.single_mut() {
        transform.rotation = Quat::from_euler(EulerRot::YXZ, free.yaw, free.pitch, 0.0);
    }
}

/// Handle keyboard input for camera movement.
/// - WASD: Move horizontally (ignoring pitch)
/// - Q/E: Move vertically up/down
/// - Shift: Fast movement
/// - Mouse wheel: Move along camera's facing direction
fn keyboard_movement(
    mut cam_q: Query<&mut Transform, With<Camera3d>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut mouse_wheel: MessageReader<MouseWheel>,
    time: Res<Time>,
    free: Res<FreeCam>,
) {
    let Ok(mut transform) = cam_q.single_mut() else {
        return;
    };

    let is_fast = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let speed_multiplier = if is_fast { free.fast_multiplier } else { 1.0 };

    // WASD movement on horizontal plane (based on yaw only, ignoring pitch)
    let horizontal_dir = calculate_horizontal_movement(&keys, free.yaw);
    if horizontal_dir != Vec3::ZERO {
        let delta = horizontal_dir * free.speed * speed_multiplier * time.delta_secs();
        transform.translation += delta;
    }

    // Mouse wheel movement along camera's facing direction (includes pitch)
    let scroll_amount = calculate_scroll_amount(&mut mouse_wheel);
    if scroll_amount != 0.0 {
        let forward = Vec3::from(transform.forward());
        let delta =
            forward * scroll_amount * free.speed * speed_multiplier * SCROLL_SPEED_MULTIPLIER;
        transform.translation += delta;
    }
}

// ============================================================================
// HELPER FUNCTIONS
// ============================================================================

/// Calculate horizontal movement direction from WASD and Q/E keys.
fn calculate_horizontal_movement(keys: &ButtonInput<KeyCode>, yaw: f32) -> Vec3 {
    // Compute lateral basis from yaw only (ignore pitch) so WASD is always horizontal
    // Bevy's forward at yaw=0 is -Z
    let forward_lateral = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
    let right_lateral = Vec3::new(yaw.cos(), 0.0, -yaw.sin());

    let mut dir = Vec3::ZERO;

    // WASD for horizontal movement
    if keys.pressed(KeyCode::KeyW) {
        dir += forward_lateral;
    }
    if keys.pressed(KeyCode::KeyS) {
        dir -= forward_lateral;
    }
    if keys.pressed(KeyCode::KeyA) {
        dir -= right_lateral;
    }
    if keys.pressed(KeyCode::KeyD) {
        dir += right_lateral;
    }

    // Q/E for vertical movement
    if keys.pressed(KeyCode::KeyQ) {
        dir.y += 1.0;
    }
    if keys.pressed(KeyCode::KeyE) {
        dir.y -= 1.0;
    }

    if dir.length_squared() > 0.0 {
        dir.normalize()
    } else {
        Vec3::ZERO
    }
}

/// Calculate total scroll amount from mouse wheel events.
fn calculate_scroll_amount(mouse_wheel: &mut MessageReader<MouseWheel>) -> f32 {
    let mut scroll = 0.0;
    for ev in mouse_wheel.read() {
        let dy = match ev.unit {
            MouseScrollUnit::Line => ev.y,
            MouseScrollUnit::Pixel => ev.y * PIXEL_SCROLL_SENSITIVITY,
        };
        scroll += dy;
    }
    scroll
}
