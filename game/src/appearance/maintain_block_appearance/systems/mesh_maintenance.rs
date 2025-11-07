use bevy::prelude::*;
use std::collections::{HashMap, HashSet};

use crate::appearance::{my_appearance_handles, BlockAppearance};
use crate::utils::broad_cell::BroadCell;
use crate::*;

use super::super::block_rendering_mapping::BlockRenderingMapping;
use super::super::config::{MeshConfig, MeshEditConfig};
use super::super::mesh::{add_blocks, create_mesh_with_capacity, remove_blocks};
use super::super::types::{BlockRendering, BlockRenderingID};

/// Main system that maintains the merged mesh representation of blocks
pub fn maintain_merged_mesh_invariant(
    mut commands: Commands,
    all_blocks: Query<
        (Entity, &BlockAppearance, &Transform, Option<&Scalable>),
        (
            With<PartOfEnvironment>,
            Or<(With<Disabled>, Without<Disabled>)>,
        ),
    >,
    added_or_changed_blocks: Query<
        Entity,
        (
            With<MeshOrMaterialChanged>,
            With<BlockAppearance>,
            Or<(With<Disabled>, Without<Disabled>)>,
        ),
    >,
    mut removed_blocks: RemovedComponents<BlockAppearance>,
    mut block_rendering: Query<(Entity, &mut BlockRendering, &Mesh3d)>,
    mut block_rendering_mapping: ResMut<BlockRenderingMapping>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    asset_server: Res<AssetServer>,
    mut my_appearance_handles: ResMut<MyAppearanceHandles>,
) {
    // Early exit if nothing changed
    let changed_count = added_or_changed_blocks.iter().count();
    let removed_entities: Vec<Entity> = removed_blocks.read().collect();

    if changed_count == 0 && removed_entities.is_empty() {
        return;
    }

    // Collect entities that need processing
    let entities_to_remove: HashSet<Entity> = added_or_changed_blocks
        .iter()
        .chain(removed_entities.iter().copied())
        .collect();

    let blocks_to_add = collect_blocks_to_add(&all_blocks, &added_or_changed_blocks);

    // Process removals
    process_removals(
        &mut block_rendering,
        &mut block_rendering_mapping,
        &mut meshes,
        &entities_to_remove,
    );

    // Process additions
    process_additions(
        &mut commands,
        &mut block_rendering,
        &mut block_rendering_mapping,
        &mut meshes,
        &mut materials,
        &asset_server,
        blocks_to_add,
        my_appearance_handles,
    );

    // Clean up change markers
    for entity in added_or_changed_blocks.iter() {
        commands.entity(entity).remove::<MeshOrMaterialChanged>();
    }
}

fn collect_blocks_to_add(
    all_blocks: &Query<
        (Entity, &BlockAppearance, &Transform, Option<&Scalable>),
        (
            With<PartOfEnvironment>,
            Or<(With<Disabled>, Without<Disabled>)>,
        ),
    >,
    changed_blocks: &Query<
        Entity,
        (
            With<MeshOrMaterialChanged>,
            With<BlockAppearance>,
            Or<(With<Disabled>, Without<Disabled>)>,
        ),
    >,
) -> HashMap<BlockRenderingID, Vec<(Entity, Transform)>> {
    let mut blocks_to_add: HashMap<BlockRenderingID, Vec<(Entity, Transform)>> = HashMap::new();

    for candidate in changed_blocks.iter() {
        if let Ok((entity, block_appearance, transform, _)) = all_blocks.get(candidate) {
            let id = BlockRenderingID(
                broader_cell_from_transform(transform),
                block_appearance.clone(),
            );
            blocks_to_add
                .entry(id)
                .or_default()
                .push((entity, *transform));
        }
    }

    blocks_to_add
}

fn process_removals(
    block_rendering: &mut Query<(Entity, &mut BlockRendering, &Mesh3d)>,
    block_rendering_mapping: &mut ResMut<BlockRenderingMapping>,
    meshes: &mut ResMut<Assets<Mesh>>,
    entities_to_remove: &HashSet<Entity>,
) {
    let to_remove_by_id = block_rendering_mapping
        .organize_entities_by_block_rendering_id(entities_to_remove.iter().copied().collect());

    for (_, mut rendering, mesh_handle) in block_rendering.iter_mut() {
        if let Some(blocks) = to_remove_by_id.get(&rendering.id) {
            if let Some(mesh) = meshes.get_mut(&mesh_handle.0) {
                remove_blocks(mesh, rendering.as_mut(), blocks.clone());
            }

            for entity in blocks.iter().copied() {
                block_rendering_mapping.remove(entity);
            }
        }
    }
}

fn process_additions(
    commands: &mut Commands,
    block_rendering: &mut Query<(Entity, &mut BlockRendering, &Mesh3d)>,
    block_rendering_mapping: &mut ResMut<BlockRenderingMapping>,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    asset_server: &Res<AssetServer>,
    blocks_to_add: HashMap<BlockRenderingID, Vec<(Entity, Transform)>>,

    mut my_appearance_handles: ResMut<MyAppearanceHandles>,
) {
    for (block_rendering_id, block_entries) in blocks_to_add {
        if let Some((rendering_entity, mut rendering, mesh_handle)) = block_rendering
            .iter_mut()
            .find(|(_, br, _)| br.id == block_rendering_id)
        {
            add_to_existing_rendering(
                commands,
                rendering_entity,
                rendering.as_mut(),
                mesh_handle,
                meshes,
                block_rendering_mapping,
                block_rendering_id,
                block_entries,
            );
        } else {
            let material_handle =
                my_appearance_handles.get_handle(asset_server, materials, block_rendering_id.1);
            create_new_rendering(
                commands,
                meshes,
                material_handle,
                block_rendering_mapping,
                block_rendering_id,
                block_entries,
            );
        }
    }
}

fn add_to_existing_rendering(
    commands: &mut Commands,
    rendering_entity: Entity,
    rendering: &mut BlockRendering,
    mesh_handle: &Mesh3d,
    meshes: &mut ResMut<Assets<Mesh>>,
    block_rendering_mapping: &mut ResMut<BlockRenderingMapping>,
    block_rendering_id: BlockRenderingID,
    block_entries: Vec<(Entity, Transform)>,
) {
    if let Some(mesh) = meshes.get_mut(&mesh_handle.0) {


        let assignments = add_blocks(mesh, rendering, block_entries);

        for (entity, _) in assignments {
            block_rendering_mapping.insert(entity, block_rendering_id);
        }

        // Update AABB
        use bevy::camera::primitives::MeshAabb;
        if let Some(aabb) = mesh.compute_aabb() {
            commands.entity(rendering_entity).insert(aabb);
        }
    }
}

fn create_new_rendering(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    material_handle: Handle<StandardMaterial>,
    block_rendering_mapping: &mut ResMut<BlockRenderingMapping>,
    block_rendering_id: BlockRenderingID,
    block_entries: Vec<(Entity, Transform)>,
) {
    let mut new_rendering = BlockRendering::new(block_rendering_id);
    let mut new_mesh = create_mesh_with_capacity(MeshConfig::DEFAULT_BLOCK_CAPACITY);

    let assignments = add_blocks(&mut new_mesh, &mut new_rendering, block_entries);

    for (entity, _) in &assignments {
        block_rendering_mapping.insert(*entity, block_rendering_id);
    }

    let mesh_handle = meshes.add(new_mesh);

    commands.spawn((
        new_rendering,
        Mesh3d(mesh_handle),
        MeshMaterial3d::<StandardMaterial>(material_handle),
        Transform::default(),
    ));
}

fn broader_cell_from_transform(transform: &Transform) -> BroadCell {
    let broad_cell = BroadCell::from_position(transform.translation);
    broad_cell.turn_into_broader_phase_by(MeshEditConfig::BROAD_CELL_GROUPING)
}
