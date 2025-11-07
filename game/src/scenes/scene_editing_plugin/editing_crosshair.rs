use crate::*;
use bevy::prelude::*;

use super::constants::*;

#[derive(Component)]
pub struct EditingCrosshair;

pub fn editing_crosshair_plugin(app: &mut App) {
    app.add_systems(OnEnter(GameMode::Editing), spawn_crosshair)
        .add_systems(OnExit(GameMode::Editing), despawn_crosshair)
        .add_systems(
            Update,
            update_crosshair_position.run_if(in_state(GameMode::Editing)),
        );
}

fn spawn_crosshair(
    mut commands: Commands,
    cam_q: Query<&GlobalTransform, With<Camera3d>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Ok(cam_xf) = cam_q.single() else {
        return;
    };

    let position = cam_xf.translation() + Vec3::from(cam_xf.forward()) * CROSSHAIR_DISTANCE;
    let mesh = meshes.add(Sphere::new(CROSSHAIR_SIZE));
    let material = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        ..default()
    });

    commands.spawn((
        EditingCrosshair,
        Transform::from_translation(position),
        Mesh3d(mesh),
        MeshMaterial3d(material),
    ));
}

fn despawn_crosshair(mut commands: Commands, q: Query<Entity, With<EditingCrosshair>>) {
    for entity in &q {
        commands.entity(entity).despawn();
    }
}

fn update_crosshair_position(
    cam_q: Query<&GlobalTransform, (With<Camera3d>, Without<EditingCrosshair>)>,
    mut crosshair_q: Query<&mut Transform, With<EditingCrosshair>>,
) {
    let Ok(cam_xf) = cam_q.single() else {
        return;
    };
    let Ok(mut transform) = crosshair_q.single_mut() else {
        return;
    };

    let forward = Vec3::from(cam_xf.forward());
    transform.translation = cam_xf.translation() + forward * CROSSHAIR_DISTANCE;
}
