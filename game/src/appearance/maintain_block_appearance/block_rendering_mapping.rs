use crate::*;

use super::BlockRenderingID;

#[derive(Resource, Default)]
pub struct BlockRenderingMapping {
    entities_to_block_rendering_id: HashMap<Entity, BlockRenderingID>,
}

impl BlockRenderingMapping {
    pub fn insert(&mut self, entity: Entity, block_rendering_id: BlockRenderingID) {
        self.entities_to_block_rendering_id
            .insert(entity, block_rendering_id);
    }

    pub fn remove(&mut self, entity: Entity) -> Option<BlockRenderingID> {
        self.entities_to_block_rendering_id.remove(&entity)
    }

    pub fn organize_entities_by_block_rendering_id(
        &self,
        entities: Vec<Entity>,
    ) -> HashMap<BlockRenderingID, Vec<Entity>> {
        let mut result: HashMap<BlockRenderingID, Vec<Entity>> = HashMap::new();

        for entity in entities {
            if let Some(block_rendering_id) = self.get_block_rendering_id_of_entity(entity) {
                result
                    .entry(*block_rendering_id)
                    .or_insert_with(Vec::new)
                    .push(entity);
            }
        }

        result
    }

    fn get_block_rendering_id_of_entity(&self, entity: Entity) -> Option<&BlockRenderingID> {
        self.entities_to_block_rendering_id.get(&entity)
    }
}
