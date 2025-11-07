use bevy::prelude::*;

use crate::cameras::CameraState;
use crate::utils::ray_cube_intersection::{
    calculate_placement_position, find_nearest_cube_intersection,
};
use crate::*;

mod constants;
use constants::*;

mod all_scene_origin_points;
pub use all_scene_origin_points::SceneOriginPointsResource;

mod item_to_place;
pub use item_to_place::ItemToPlace;

mod editing_preview;
pub use editing_preview::EditingPreview;

mod editing_crosshair;

pub fn scene_editing_plugin(app: &mut App) {
    app.add_plugins((
        item_to_place::item_to_place_plugin,
        editing_preview::editing_preview_plugin,
        editing_crosshair::editing_crosshair_plugin,
        all_scene_origin_points::all_scene_origin_points_plugin,
    ))
    .add_systems(OnEnter(GameMode::Editing), set_camera_to_free)
    .add_systems(OnEnter(GameMode::Snake), set_camera_to_follow)
    .add_systems(Update, toggle_game_mode)
    .add_systems(
        Update,
        (place_item_on_click, delete_item_on_right_click, save_scene_on_key)
            .run_if(in_state(GameMode::Editing)),
    );
}



fn toggle_game_mode(
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<State<GameMode>>,
    mut next: ResMut<NextState<GameMode>>,
) {
    if keys.just_pressed(KeyCode::KeyF) {
        let new_mode = match state.get() {
            GameMode::Snake => GameMode::Editing,
            GameMode::Editing => GameMode::Snake,
        };
        next.set(new_mode);
    }
}




fn set_camera_to_free(mut next_camera: ResMut<NextState<CameraState>>) {
    next_camera.set(CameraState::Free);
}

fn set_camera_to_follow(mut next_camera: ResMut<NextState<CameraState>>) {
    next_camera.set(CameraState::Follow);
}

fn save_scene_on_key(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut event_writer: MessageWriter<SaveSerializedScene>,
) {
    if keyboard.just_pressed(KeyCode::KeyP) {
        event_writer.write(SaveSerializedScene);
    }
}

fn get_camera_ray(cam: &GlobalTransform) -> (Vec3, Vec3) {
    let ray_origin = cam.translation();
    let ray_direction = cam.forward().normalize();
    (ray_origin, ray_direction)
}

fn calculate_target_position(
    cam_xf: &GlobalTransform,
    environment_q: &Query<&Transform, (With<PartOfEnvironment>, Without<EditingPreview>)>,
) -> Vec3 {
    let (ray_origin, ray_direction) = get_camera_ray(cam_xf);
    let environment_positions = environment_q
        .iter()
        .map(|t| (Entity::PLACEHOLDER, t.translation));

    if let Some((_entity, hit)) =
        find_nearest_cube_intersection(ray_origin, ray_direction, environment_positions)
    {
        calculate_placement_position(&hit)
    } else {
        let pos = ray_origin + ray_direction * PLACEMENT_FALLBACK_DISTANCE;
        Vec3::new(pos.x.round(), pos.y.round(), pos.z.round())
    }
}

fn delete_item_on_right_click(
    mut commands: Commands,
    mouse: Res<ButtonInput<MouseButton>>,
    cam_q: Query<&GlobalTransform, With<Camera3d>>,
    deletables_q: Query<(Entity, &Transform), With<PartOfEnvironment>>,
) {
    if !mouse.just_pressed(MouseButton::Right) {
        return;
    }

    let Ok(cam_xf) = cam_q.single() else {
        return;
    };

    let (ray_origin, ray_direction) = get_camera_ray(cam_xf);
    let deletable_positions = deletables_q
        .iter()
        .map(|(entity, transform)| (entity, transform.translation));

    if let Some((hit_entity, _hit)) =
        find_nearest_cube_intersection(ray_origin, ray_direction, deletable_positions)
    {
        commands.entity(hit_entity).despawn();
    }
}

fn place_item_on_click(
    mut commands: Commands,
    mouse: Res<ButtonInput<MouseButton>>,
    cam_q: Query<&GlobalTransform, With<Camera3d>>,
    environment_q: Query<&Transform, (With<PartOfEnvironment>, Without<EditingPreview>)>,
    item_to_place: Res<ItemToPlace>,
    scene_origin_points: Res<SceneOriginPointsResource>,
) {
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }

    let Ok(cam_xf) = cam_q.single() else {
        return;
    };

    let position = calculate_target_position(cam_xf, &environment_q);

    let Some(scene_origin) = scene_origin_points.current_entity() else {
        warn!("Cannot place item: no SceneOriginPoint selected");
        return;
    };

    item_to_place.spawn(
        commands,
        Transform::from_translation(position),
        PartOfScene(scene_origin),
    );
}
