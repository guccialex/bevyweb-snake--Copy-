use crate::*;
use bevy::prelude::*;

/// Marker component:
/// When added to an entity, all other entities (without this component)
/// that occupy the same grid cell as this entity will be despawned.
/// Uses crate::are_transforms_in_the_same_cell for cell comparison.
#[derive(Component, Default, Clone, Copy, Reflect)]
#[reflect(Component)]
pub struct DeleteEntitiesOverlappingWith;

pub fn delete_entities_overlapping_with_plugin(app: &mut App) {
    app.add_systems(PreUpdate, delete_overlapping);
}

fn delete_overlapping(
    mut commands: Commands,
    markers: Query<(&Transform), Added<DeleteEntitiesOverlappingWith>>,
    others: Query<
        (Entity, &Transform),
        (
            With<PartOfEnvironment>,
            Without<DeleteEntitiesOverlappingWith>,
        ),
    >,
) {
    for marker_transform in markers.iter() {
        for (other_entity, other_transform) in others.iter() {
            if NarrowCell::are_transforms_in_the_same_cell(marker_transform, other_transform) {
                // Despawn the other entity if it shares the same cell.
                commands.entity(other_entity).despawn();

                // // Instead of despawning (which can race with other systems inserting Disabled),
                // // mark the entity as Disabled to avoid panics from inserting components on a despawned entity.
                // commands.entity(other_entity).insert(Disabled);
            }
        }
    }
}
