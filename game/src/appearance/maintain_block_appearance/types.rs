use crate::appearance::block_appearance::BlockMaterial;
use crate::utils::broad_cell::BroadCell;
use crate::BlockAppearance;
use bevy::prelude::*;

/// Index into a merged mesh for a specific block
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BlockMeshIndex(pub usize);

impl BlockMeshIndex {
    const VERTICES_PER_BLOCK: usize = 24;
    const INDICES_PER_BLOCK: usize = 36;

    pub fn get_vertex_indices(&self) -> std::ops::Range<usize> {
        let start = self.0 * Self::VERTICES_PER_BLOCK;
        let end = start + Self::VERTICES_PER_BLOCK;
        start..end
    }

    pub fn get_index_range(&self) -> std::ops::Range<usize> {
        let start = self.0 * Self::INDICES_PER_BLOCK;
        let end = start + Self::INDICES_PER_BLOCK;
        start..end
    }
}

/// Unique identifier for a block rendering entity (combines spatial and material info)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BlockRenderingID(pub BroadCell, pub BlockAppearance);

/// Component that manages a merged mesh of multiple blocks
#[derive(Component)]
pub struct BlockRendering {
    pub id: BlockRenderingID,
    entities_and_indices: bimap::BiMap<BlockMeshIndex, Entity>,
}

impl BlockRendering {
    pub fn new(id: BlockRenderingID) -> Self {
        Self {
            id,
            entities_and_indices: bimap::BiMap::new(),
        }
    }

    pub fn get_available_block_mesh_indices(&self, amount: usize) -> Vec<BlockMeshIndex> {
        (0..)
            .map(BlockMeshIndex)
            .filter(|idx| !self.entities_and_indices.contains_left(idx))
            .take(amount)
            .collect()
    }

    pub fn assign_entity_to_index(&mut self, entity: Entity, index: BlockMeshIndex) {
        self.entities_and_indices.insert(index, entity);
    }

    pub fn remove_entity(&mut self, entity: Entity) -> Option<BlockMeshIndex> {
        self.entities_and_indices
            .remove_by_right(&entity)
            .map(|(index, _)| index)
    }
}
