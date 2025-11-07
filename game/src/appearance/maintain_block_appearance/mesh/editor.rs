use bevy::math::{Vec2, Vec3};
use bevy::mesh::Indices;
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use rand::Rng;

use super::super::config::{MeshConfig, MeshEditConfig};
use super::super::types::{BlockMeshIndex, BlockRendering};
use super::super::uv_mapping::UvMapper;

/// Removes blocks from a mesh by zeroing vertices and creating degenerate triangles
pub fn remove_blocks(mesh: &mut Mesh, rendering: &mut BlockRendering, entities: Vec<Entity>) {
    let indices_to_clear: Vec<BlockMeshIndex> = entities
        .iter()
        .filter_map(|&entity| rendering.remove_entity(entity))
        .collect();

    zero_vertices(mesh, &indices_to_clear);
    collapse_triangles(mesh, &indices_to_clear);
}

/// Adds blocks to a mesh at available indices
pub fn add_blocks(
    mesh: &mut Mesh,
    rendering: &mut BlockRendering,
    blocks: Vec<(Entity, Transform)>,
) -> Vec<(Entity, BlockMeshIndex)> {
    let mut available_indices = rendering.get_available_block_mesh_indices(blocks.len());
    let uv_mapper = UvMapper::default();
    let mut assignments = Vec::with_capacity(blocks.len());

    info!("adding {} blocks", blocks.len());

    for (entity, transform) in blocks {
        if let Some(mesh_index) = available_indices.pop() {
            write_block_to_mesh(mesh, &transform, mesh_index, &uv_mapper);
            rendering.assign_entity_to_index(entity, mesh_index);
            assignments.push((entity, mesh_index));
        }
    }

    //mesh.generate_tangents();

    assignments
}

fn zero_vertices(mesh: &mut Mesh, indices: &[BlockMeshIndex]) {
    if let Some(VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    {
        for mesh_index in indices {
            for idx in mesh_index.get_vertex_indices() {
                if idx < positions.len() {
                    positions[idx] = [0.0, 0.0, 0.0];
                }
            }
        }
    }
}

fn collapse_triangles(mesh: &mut Mesh, indices: &[BlockMeshIndex]) {
    if let Some(mesh_indices) = mesh.indices_mut() {
        match mesh_indices {
            Indices::U16(data) => collapse_triangles_impl(data, indices),
            Indices::U32(data) => collapse_triangles_impl(data, indices),
        }
    }
}

fn collapse_triangles_impl<T: Copy>(data: &mut [T], indices: &[BlockMeshIndex]) {
    for mesh_index in indices {
        let range = mesh_index.get_index_range();
        if range.end <= data.len() {
            for tri_start in (range.start..range.end).step_by(3) {
                let first = data[tri_start];
                data[tri_start + 1] = first;
                data[tri_start + 2] = first;
            }
        }
    }
}

fn write_block_to_mesh(
    mesh: &mut Mesh,
    transform: &Transform,
    mesh_index: BlockMeshIndex,
    uv_mapper: &UvMapper,
) {
    let vertex_start = mesh_index.0 * MeshConfig::VERTICES_PER_BLOCK;

    // Transform vertices
    let (world_positions, jittered_positions) = transform_vertices(transform, vertex_start, mesh);

    write_positions(mesh, vertex_start, &jittered_positions);
    write_normals(mesh, transform, vertex_start);
    write_tangents(mesh, transform, vertex_start, uv_mapper);
    write_uvs(mesh, vertex_start, &world_positions, uv_mapper);
    write_indices(mesh, mesh_index, vertex_start);
}

fn transform_vertices(
    transform: &Transform,
    vertex_start: usize,
    mesh: &Mesh,
) -> (
    [Vec3; MeshConfig::VERTICES_PER_BLOCK],
    [Vec3; MeshConfig::VERTICES_PER_BLOCK],
) {
    let total_vertices = mesh
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .and_then(|attr| match attr {
            VertexAttributeValues::Float32x3(values) => Some(values.len()),
            _ => None,
        })
        .unwrap_or(0);

    if vertex_start + MeshConfig::VERTICES_PER_BLOCK > total_vertices {
        return (
            [Vec3::ZERO; MeshConfig::VERTICES_PER_BLOCK],
            [Vec3::ZERO; MeshConfig::VERTICES_PER_BLOCK],
        );
    }

    let safe_scale = Vec3::new(
        if transform.scale.x.abs() > f32::EPSILON {
            transform.scale.x
        } else {
            1.0
        },
        if transform.scale.y.abs() > f32::EPSILON {
            transform.scale.y
        } else {
            1.0
        },
        if transform.scale.z.abs() > f32::EPSILON {
            transform.scale.z
        } else {
            1.0
        },
    );

    let mut rng = rand::rng();
    let mut world_positions = [Vec3::ZERO; MeshConfig::VERTICES_PER_BLOCK];
    let mut jittered_positions = [Vec3::ZERO; MeshConfig::VERTICES_PER_BLOCK];

    for (i, local) in MeshConfig::LOCAL_VERTICES.iter().enumerate() {
        let local_vec = Vec3::from_array(*local);
        let world = transform.rotation * (local_vec * transform.scale) + transform.translation;
        world_positions[i] = world;

        let jitter = Vec3::new(
            (rng.random::<f32>() - 0.5) * MeshEditConfig::JITTER_AMOUNT,
            (rng.random::<f32>() - 0.5) * MeshEditConfig::JITTER_AMOUNT,
            (rng.random::<f32>() - 0.5) * MeshEditConfig::JITTER_AMOUNT,
        );
        jittered_positions[i] = world + jitter;
    }

    (world_positions, jittered_positions)
}

fn write_positions(mesh: &mut Mesh, vertex_start: usize, positions: &[Vec3]) {
    if let Some(VertexAttributeValues::Float32x3(mesh_positions)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    {
        let end = vertex_start + positions.len();
        if end <= mesh_positions.len() {
            for (i, pos) in positions.iter().enumerate() {
                mesh_positions[vertex_start + i] = pos.to_array();
            }
        }
    }
}

fn write_normals(mesh: &mut Mesh, transform: &Transform, vertex_start: usize) {
    let safe_scale = Vec3::new(
        if transform.scale.x.abs() > f32::EPSILON {
            transform.scale.x
        } else {
            1.0
        },
        if transform.scale.y.abs() > f32::EPSILON {
            transform.scale.y
        } else {
            1.0
        },
        if transform.scale.z.abs() > f32::EPSILON {
            transform.scale.z
        } else {
            1.0
        },
    );

    if let Some(VertexAttributeValues::Float32x3(normals)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_NORMAL)
    {
        let end = vertex_start + MeshConfig::VERTICES_PER_BLOCK;
        if end <= normals.len() {
            for (i, local_normal) in MeshConfig::LOCAL_NORMALS.iter().enumerate() {
                let local_vec = Vec3::from_array(*local_normal);
                let adjusted = Vec3::new(
                    local_vec.x / safe_scale.x,
                    local_vec.y / safe_scale.y,
                    local_vec.z / safe_scale.z,
                );
                let rotated = transform.rotation * adjusted;
                normals[vertex_start + i] = rotated.normalize_or_zero().to_array();
            }
        }
    }
}

fn write_tangents(
    mesh: &mut Mesh,
    transform: &Transform,
    vertex_start: usize,
    uv_mapper: &UvMapper,
) {
    // First collect normals to avoid borrowing issues
    let mut computed_normals = [Vec3::ZERO; MeshConfig::VERTICES_PER_BLOCK];
    if let Some(VertexAttributeValues::Float32x3(normals_ref)) =
        mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
    {
        for i in 0..MeshConfig::VERTICES_PER_BLOCK {
            let idx = vertex_start + i;
            if idx < normals_ref.len() {
                computed_normals[i] = Vec3::from_array(normals_ref[idx]);
            }
        }
    }

    if let Some(VertexAttributeValues::Float32x4(tangents)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_TANGENT)
    {
        let end = vertex_start + MeshConfig::VERTICES_PER_BLOCK;
        if end <= tangents.len() {
            let u_axis = uv_mapper.get_u_axis();
            let v_axis = uv_mapper.get_v_axis();

            for i in 0..MeshConfig::VERTICES_PER_BLOCK {
                let normal = computed_normals[i];
                let tangent_dir = u_axis - normal * u_axis.dot(normal);
                let tangent = tangent_dir.normalize_or_zero();
                let bitangent = normal.cross(tangent);
                let handedness = if bitangent.dot(v_axis) >= 0.0 {
                    1.0
                } else {
                    -1.0
                };

                tangents[vertex_start + i] = [tangent.x, tangent.y, tangent.z, handedness];
            }
        }
    }
}

fn write_uvs(mesh: &mut Mesh, vertex_start: usize, world_positions: &[Vec3], uv_mapper: &UvMapper) {
    if let Some(VertexAttributeValues::Float32x2(uvs)) = mesh.attribute_mut(Mesh::ATTRIBUTE_UV_0) {
        let end = vertex_start + world_positions.len();
        if end <= uvs.len() {
            for (i, world_pos) in world_positions.iter().enumerate() {
                let uv = uv_mapper.world_to_uv(*world_pos);
                uvs[vertex_start + i] = uv.to_array();
            }
        }
    }
}

fn write_indices(mesh: &mut Mesh, mesh_index: BlockMeshIndex, vertex_start: usize) {
    if let Some(indices) = mesh.indices_mut() {
        let index_range = mesh_index.get_index_range();
        let vertex_start_u32 = vertex_start as u32;

        match indices {
            Indices::U16(data) => {
                if index_range.end <= data.len() {
                    for (i, local_idx) in MeshConfig::LOCAL_INDICES.iter().enumerate() {
                        data[index_range.start + i] = (vertex_start_u32 + local_idx) as u16;
                    }
                }
            }
            Indices::U32(data) => {
                if index_range.end <= data.len() {
                    for (i, local_idx) in MeshConfig::LOCAL_INDICES.iter().enumerate() {
                        data[index_range.start + i] = vertex_start_u32 + local_idx;
                    }
                }
            }
        }
    }
}
