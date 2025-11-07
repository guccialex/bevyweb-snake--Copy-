use bevy::ecs::entity_disabling::Disabled;
use bevy::prelude::*;

use crate::utils::BroadCell;
use crate::*;
// Prefer Bevy's fast hash collections
use bevy::platform::collections::HashMap;

#[derive(Resource)]
pub struct PositionCache {
    // Broad-phase only: Vec membership per BroadCell
    bucket_to_entity: HashMap<BroadCell, Vec<Entity>>,

    // Reverse mapping: current BroadCell for an entity
    entity_to_bucket: HashMap<Entity, BroadCell>,

    // Track precise narrow cell for exact queries
    entity_to_narrow_cell: HashMap<Entity, NarrowCell>,
}

impl Default for PositionCache {
    fn default() -> Self {
        Self {
            bucket_to_entity: HashMap::default(),
            entity_to_bucket: HashMap::default(),
            entity_to_narrow_cell: HashMap::default(),
        }
    }
}

impl PositionCache {
    fn print_self(&self) {
        use bevy::prelude::*;
        info!(
            "SpatialHash3D number of entities: {}, number of buckets: {}",
            self.entity_to_bucket.len(),
            self.bucket_to_entity.len()
        );
    }

    fn entity_position_upserts(&mut self, updates: Vec<(Entity, NarrowCell)>) {
        for (id, pos) in updates {
            self.entity_position_upsert(id, pos);
        }
    }

    fn entity_position_upsert(&mut self, id: Entity, pos: NarrowCell) {
        let new_broad = BroadCell::from_narrow_cell(&pos);

        // Fast path: unchanged narrow cell and bucket
        if let (Some(&old_broad), Some(&old_narrow)) = (
            self.entity_to_bucket.get(&id),
            self.entity_to_narrow_cell.get(&id),
        ) {
            if old_broad == new_broad && old_narrow == pos {
                return;
            }
            // Remove from old bucket (linear search + swap_remove)
            if let Some(vec) = self.bucket_to_entity.get_mut(&old_broad) {
                if let Some(idx) = vec.iter().position(|&e| e == id) {
                    vec.swap_remove(idx);
                }
                if vec.is_empty() {
                    self.bucket_to_entity.remove(&old_broad);
                }
            }
        }

        // Insert into new bucket
        self.bucket_to_entity.entry(new_broad).or_default().push(id);
        self.entity_to_bucket.insert(id, new_broad);
        self.entity_to_narrow_cell.insert(id, pos);
    }

    pub fn get_n_closest_points(&self, target: NarrowCell, range: i32) -> Vec<Entity> {
        if range == 0 {
            return Vec::new();
        }

        let center = BroadCell::from_narrow_cell(&target);

        let mut candidate_entities = Vec::new();

        for cell in center.get_all_broad_cells_closer_than_r(range) {
            if let Some(entities) = self.bucket_to_entity.get(&cell) {
                candidate_entities.extend_from_slice(entities);
            }
        }

        candidate_entities
    }

    pub fn get_entities_in_narrow_cell(&self, pos: NarrowCell) -> Vec<Entity> {
        // Exact narrow-cell lookup by filtering the broad bucket using entity_to_narrow_cell
        let bc = BroadCell::from_narrow_cell(&pos);
        if let Some(vec) = self.bucket_to_entity.get(&bc) {
            let mut out = Vec::new();
            out.reserve(vec.len());
            for &e in vec.iter() {
                if self.entity_to_narrow_cell.get(&e) == Some(&pos) {
                    out.push(e);
                }
            }
            out
        } else {
            Vec::new()
        }
    }

    /// Returns a copy of the entities currently tracked in the given `BroadCell`.
    /// If none are tracked, returns an empty Vec.
    pub fn get_entities_in_broad_cell(&self, bc: BroadCell) -> Vec<Entity> {
        if let Some(vec) = self.bucket_to_entity.get(&bc) {
            return vec.clone();
        }
        Vec::new()
    }

    pub fn get_entities_in_broad_cells(&self, bc: &[BroadCell]) -> Vec<Entity> {
        let mut out = Vec::new();
        for &b in bc {
            if let Some(vec) = self.bucket_to_entity.get(&b) {
                out.extend_from_slice(vec);
            }
        }
        out
    }
}

#[derive(Component, Default)]
pub struct TrackPositionCache;

fn update_position_cache(
    q_added_or_changed: Query<
        (Entity, &Transform, &TrackPositionCache),
        (Or<(Added<Transform>, Changed<Transform>)>,),
    >,
    mut cache: ResMut<PositionCache>,
) {
    if q_added_or_changed.is_empty() {
        return;
    }

    // Simple, serial update path
    for (entity, tr, _) in &q_added_or_changed {
        let pos = NarrowCell::from_position(tr.translation);
        cache.entity_position_upsert(entity, pos);
    }

}

/// PositionCache plugin: maintains the cache and exposes `PositionCache` resource.
pub fn position_cache_plugin(app: &mut App) {
    app.init_resource::<PositionCache>()
        .add_systems(First, update_position_cache);
}
