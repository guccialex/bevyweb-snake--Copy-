use bevy::prelude::*;

// Relationship: a particle box Owns particles; particles are OwnedBy a box.
#[derive(Component)]
#[relationship_target(relationship = OwnedByRelationship)]
pub struct OwnsRelationship(Vec<Entity>);
impl OwnsRelationship {
    pub fn get_owned(&self) -> &Vec<Entity> {
        &self.0
    }
}

#[derive(Component)]
#[relationship(relationship_target = OwnsRelationship)]
pub struct OwnedByRelationship {
    #[relationship]
    pub target: Entity,
}
