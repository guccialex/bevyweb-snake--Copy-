use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowResized};

/// Controls how FOV responds to aspect ratio:
/// - 0.0 => keep vertical FOV constant (Bevy default)
/// - 1.0 => keep horizontal FOV constant (Option A behavior)
/// - 0.5 => approximately keeps diagonal coverage constant
/// Values in [0,1] smoothly interpolate between these extremes.
const FOV_ASPECT_RESPONSE_K: f32 = 0.25;

/// Base FOV at square aspect (1:1) in radians. This is the vertical FOV when width == height.
/// The actual vertical FOV used at runtime will be derived from this value and the current
/// aspect ratio using FOV_ASPECT_RESPONSE_K.
#[derive(Resource)]
pub struct BaseFovAtAspect1Radians(pub f32);

/// Convert a horizontal FOV to a vertical FOV for a given aspect ratio (w/h).
/// fov_y = 2 * atan( tan(fov_x/2) / aspect )
fn compute_vfov(base_fov_at_aspect1: f32, aspect: f32) -> f32 {
    let aspect = aspect.max(0.0001);
    let denom = aspect.powf(FOV_ASPECT_RESPONSE_K);
    2.0 * ((0.5 * base_fov_at_aspect1).tan() / denom).atan()
}

/// Apply the computed vertical FOV to all 3D perspective cameras.
fn apply_fixed_hfov_to_all_cameras(
    aspect: f32,
    base_fov: f32,
    mut cams: Query<&mut Projection, With<Camera3d>>,
) {
    let fov_y = compute_vfov(base_fov, aspect);
    for mut proj in &mut cams {
        if let Projection::Perspective(p) = proj.as_mut() {
            p.fov = fov_y;
        }
    }
}

/// Set initial vertical FOV from the current window size so horizontal FOV starts fixed.
fn set_initial_vfov_from_window(
    windows: Query<&Window, With<PrimaryWindow>>,
    hfov: Res<BaseFovAtAspect1Radians>,
    mut cams: Query<&mut Projection, With<Camera3d>>,
) {
    if let Ok(window) = windows.single() {
        if window.height() > 0.0 {
            let aspect = window.width() / window.height();
            apply_fixed_hfov_to_all_cameras(aspect, hfov.0, cams);
        }
    }
}

/// Keep horizontal FOV constant by updating vertical FOV on resize.
fn keep_hfov_constant_on_resize(
    mut ev: MessageReader<WindowResized>,
    hfov: Res<BaseFovAtAspect1Radians>,
    mut cams: Query<&mut Projection, With<Camera3d>>,
) {
    let last = ev.read().last().cloned();
    if let Some(e) = last {
        if e.height > 0.0 {
            let aspect = e.width / e.height;
            apply_fixed_hfov_to_all_cameras(aspect, hfov.0, cams);
        }
    }
}

/// Public plugin entry for single-file style integration.
pub fn fixed_hfov_plugin(app: &mut App) {
    // Choose your base FOV (in radians) at square aspect (1:1). 90° matches your camera spawn.
    app.insert_resource(BaseFovAtAspect1Radians(60.0_f32.to_radians()))
        .add_systems(Startup, set_initial_vfov_from_window)
        .add_systems(Update, keep_hfov_constant_on_resize);
}
