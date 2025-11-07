use bevy::prelude::*;

use super::collider::Collider;

/// Component that tracks the visual appearance entities for contact colliders.
#[derive(Component, Debug)]
#[require(Visibility)]
pub struct ColliderAppearance(pub Vec<Entity>);

/// System that adds debug mesh visualization to entities with Collider.
pub fn add_collider_visualization_system(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    colliders_query: Query<(Entity, &Collider), Without<ColliderAppearance>>,
) {
    let material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.8, 0.2, 0.2, 0.1),
        alpha_mode: AlphaMode::Blend,
        ..default()
    });

    for (entity, collider) in colliders_query.iter() {
        info!("Adding visualization to Collider entity {:?}", entity);

        let mut spawned_children: Vec<Entity> = Vec::new();

        commands.entity(entity).with_children(|parent| {
            // Use the get_meshes method to get all mesh handles and transforms
            for (mesh_handle, transform) in collider.get_meshes(&mut meshes) {
                let child = parent
                    .spawn((
                        Transform::from_matrix(transform.to_matrix()),
                        Mesh3d(mesh_handle),
                        MeshMaterial3d(material.clone()),
                        Visibility::Visible,
                        InheritedVisibility::VISIBLE,
                    ))
                    .id();

                spawned_children.push(child);
            }
        });

        commands
            .entity(entity)
            .insert(ColliderAppearance(spawned_children));
    }
}
