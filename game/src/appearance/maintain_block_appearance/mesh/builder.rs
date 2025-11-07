use bevy::asset::RenderAssetUsages;
use bevy::mesh::Indices;
use bevy::prelude::*;
use bevy::render::render_resource::PrimitiveTopology;
use rand::Rng;

use super::super::config::MeshConfig;

/// Creates a mesh with pre-allocated space for a specified number of blocks
pub fn create_mesh_with_capacity(block_count: usize) -> Mesh {
    if block_count == 0 {
        return Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
        );
    }

    let vertex_count = block_count * MeshConfig::VERTICES_PER_BLOCK;

    // Initialize all attributes with zero/default values
    let positions = vec![[0.0, 0.0, 0.0]; vertex_count];
    let normals = vec![[0.0, 0.0, 0.0]; vertex_count];
    let tangents = vec![[0.0, 0.0, 0.0, 1.0]; vertex_count];
    let uvs = generate_random_uvs(vertex_count);

    // Build index buffer
    let indices = generate_indices(block_count);

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );

    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_TANGENT, tangents);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));

    mesh
}

fn generate_random_uvs(vertex_count: usize) -> Vec<[f32; 2]> {
    let mut rng = rand::rng();
    (0..vertex_count)
        .map(|_| [rng.random(), rng.random()])
        .collect()
}

fn generate_indices(block_count: usize) -> Vec<u32> {
    let mut indices = Vec::with_capacity(block_count * MeshConfig::INDICES_PER_BLOCK);

    for block_idx in 0..block_count {
        let base = (block_idx * MeshConfig::VERTICES_PER_BLOCK) as u32;
        indices.extend(MeshConfig::LOCAL_INDICES.iter().map(|i| base + i));
    }

    indices
}
