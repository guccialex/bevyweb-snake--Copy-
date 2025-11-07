use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use crate::cameras::{CameraSettings, CameraState};
use crate::single_file_plugins::{GameAction, GameInputState};

// ============================================================================
// CONFIGURATION
// ============================================================================

/// How quickly the camera interpolates toward its targets.
const SMOOTHING: f32 = 0.07;

// Pitch angle presets (radians): negative pitches look downward
const PITCH_15_DEG: f32 = -(PI / 16.0);
const PITCH_30_DEG: f32 = -(PI / 6.0);
const PITCH_45_DEG: f32 = -FRAC_PI_4;

/// Upward offset applied to focus point when using the 15° pitch preset.
const SHALLOW_PITCH_FOCUS_OFFSET: f32 = 5.0;

// ============================================================================
// PLUGIN
// ============================================================================

/// Plugin for orbit/follow camera mode - camera orbits around player with discrete angles
pub(super) fn orbit_camera_plugin(app: &mut App) {
    app.add_systems(
        PostUpdate,
        (handle_camera_input, update_camera_transform).run_if(in_state(CameraState::Follow)),
    );
}

// ============================================================================
// SYSTEMS
// ============================================================================

/// Handle user input to update the desired camera orientation.
/// - Q/E: Rotate yaw left/right in 90° steps
/// - R: Cycle through pitch presets (15°, 30°, 45°)
fn handle_camera_input(mut camera_settings: ResMut<CameraSettings>, input: Res<GameInputState>) {
    // Yaw rotation: 90° increments
    if input.is_just_pressed(GameAction::TurnCameraLeft) {
        camera_settings.camera_should_angle =
            Quat::from_rotation_y(-FRAC_PI_2) * camera_settings.camera_should_angle;
        return;
    }
    if input.is_just_pressed(GameAction::TurnCameraRight) {
        camera_settings.camera_should_angle =
            Quat::from_rotation_y(FRAC_PI_2) * camera_settings.camera_should_angle;
        return;
    }

    // Pitch cycling: advance through preset angles
    if input.is_just_pressed(GameAction::ToggleCameraPitch) {
        let (yaw, pitch, _roll) = camera_settings.camera_should_angle.to_euler(EulerRot::YXZ);
        let new_pitch = get_next_pitch_preset(pitch);
        camera_settings.camera_should_angle = Quat::from_euler(EulerRot::YXZ, yaw, new_pitch, 0.0);
    }
}

/// Smoothly interpolate camera toward desired focus point, angle, and distance.
fn update_camera_transform(
    camera_settings: Res<CameraSettings>,
    mut camera_q: Query<&mut Transform, With<Camera3d>>,
) {
    let Ok(mut transform) = camera_q.single_mut() else {
        return;
    };

    let distance = camera_settings.distance_to_keep;
    let forward_before = transform.forward();

    // Apply focus offset for shallow pitch to see more of the environment
    let adjusted_focus = get_adjusted_focus(&camera_settings);

    // Move toward desired position (maintaining current forward direction)
    let desired_pos = adjusted_focus + (-forward_before * distance);
    transform.translation = transform.translation.lerp(desired_pos, SMOOTHING * 0.5);

    // Store current focus before rotation
    let current_focus = transform.translation + (forward_before * distance);

    // Rotate toward desired orientation
    transform.rotation = transform
        .rotation
        .slerp(camera_settings.camera_should_angle, SMOOTHING);

    // Re-establish distance to focus with new forward direction
    let forward_after = transform.forward();
    transform.translation = current_focus + (-forward_after * distance);
}

// ============================================================================
// HELPER FUNCTIONS
// ============================================================================

/// Find the next pitch preset in the cycle based on current pitch.
fn get_next_pitch_preset(current_pitch: f32) -> f32 {
    const PRESETS: [f32; 3] = [PITCH_15_DEG, PITCH_30_DEG, PITCH_45_DEG];

    // Find closest preset to current pitch
    let mut closest_idx = 0;
    let mut closest_diff = f32::MAX;
    for (i, &preset) in PRESETS.iter().enumerate() {
        let diff = (current_pitch - preset).abs();
        if diff < closest_diff {
            closest_diff = diff;
            closest_idx = i;
        }
    }

    // Return next preset (wrap around)
    let next_idx = (closest_idx + 1) % PRESETS.len();
    PRESETS[next_idx]
}

/// Calculate adjusted focus point with offset for shallow pitch angles.
fn get_adjusted_focus(camera_settings: &CameraSettings) -> Vec3 {
    let (_yaw, pitch, _roll) = camera_settings.camera_should_angle.to_euler(EulerRot::YXZ);

    if (pitch - PITCH_15_DEG).abs() < 1e-3 {
        camera_settings.camera_should_focus + Vec3::Y * SHALLOW_PITCH_FOCUS_OFFSET
    } else {
        camera_settings.camera_should_focus
    }
}
