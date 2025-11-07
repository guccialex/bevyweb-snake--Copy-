use crate::*;
use bevy::prelude::*;

use super::constants::*;

#[derive(Component)]
pub struct EditingPreview;

pub fn editing_preview_plugin(app: &mut App) {
    app.add_systems(OnEnter(GameMode::Editing), spawn_preview)
        .add_systems(OnExit(GameMode::Editing), despawn_preview)
        .add_systems(Update, update_preview_position.run_if(in_state(GameMode::Editing)));
}

fn spawn_preview(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mesh = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.0, 0.9, 0.0, EDITING_PREVIEW_ALPHA),
        alpha_mode: AlphaMode::Blend,
        ..default()
    });

    commands.spawn((
        EditingPreview,
        Transform::from_translation(Vec3::ZERO),
        Mesh3d(mesh),
        MeshMaterial3d(material),
    ));
}

fn update_preview_position(
    cam_q: Query<&GlobalTransform, (With<Camera3d>, Without<EditingPreview>)>,
    mut preview_q: Query<&mut Transform, (With<EditingPreview>, Without<Camera3d>)>,
    environment_q: Query<&Transform, (With<PartOfEnvironment>, Without<EditingPreview>)>,
) {
    let Ok(cam_xf) = cam_q.single() else {
        return;
    };
    let Ok(mut preview_transform) = preview_q.single_mut() else {
        return;
    };

    preview_transform.translation = super::calculate_target_position(cam_xf, &environment_q);
}

fn despawn_preview(mut commands: Commands, q: Query<Entity, With<EditingPreview>>) {
    for entity in &q {
        commands.entity(entity).despawn();
    }
}
