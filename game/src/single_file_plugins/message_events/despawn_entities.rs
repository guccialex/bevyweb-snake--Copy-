use bevy::prelude::*;

/// Message that despawns multiple entities.
/// 
/// # Example
/// ```
/// // Despawn a single entity
/// let msg = DespawnEntities::single(entity);
/// 
/// // Despawn multiple entities
/// let msg = DespawnEntities::new(vec![entity1, entity2, entity3]);
/// ```
#[derive(Clone)]
pub struct DespawnEntities {
    pub entities: Vec<Entity>,
}

impl DespawnEntities {
    /// Creates a new DespawnEntities message for the given entities.
    pub fn new(entities: Vec<Entity>) -> Self {
        Self { entities }
    }

    /// Convenience method to create a message that despawns a single entity.
    pub fn single(entity: Entity) -> Self {
        Self::new(vec![entity])
    }

    /// Send this message to the world by despawning all entities.
    pub fn send_to_world(&self, world: &mut World) {
        for &entity in &self.entities {
            if let Ok(entity_mut) = world.get_entity_mut(entity) {
                entity_mut.despawn();
            }
        }
    }
}
