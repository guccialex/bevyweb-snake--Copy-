use bevy::mesh::Indices;
use bevy::prelude::*;
use bevy::render::render_resource::PrimitiveTopology;
use rand::Rng;
use std::collections::{HashMap, HashSet};

/// Build a single indexed mesh from many unit cubes positioned at the given centers.
///
/// - Each tuple is `(center, color)` where `center` is the world-space center of a 1x1x1 cube.
/// - If `dont_add_internal_faces` is `true`, faces shared by adjacent voxels are omitted.
/// - Colors are palette-encoded into UVs: `u` encodes the palette index and `v` is constant.
///
/// Returns the merged `Mesh` and the palette entries as RGBA u8 (sRGB, 0-255).
pub fn create_mesh_from_voxel_positions(
    cubes: Vec<(Vec3, Color)>,
    dont_add_internal_faces: bool,
) -> (Mesh, Vec<[u8; 4]>) {
    if cubes.is_empty() {
        return (
            Mesh::new(PrimitiveTopology::TriangleList, Default::default()),
            Vec::new(),
        );
    }

    // Quantize centers to integer grid keys for robust adjacency checks.
    // We assume provided centers are close to integer coordinates.
    #[inline]
    fn key(v: Vec3) -> IVec3 {
        IVec3::new(v.x.round() as i32, v.y.round() as i32, v.z.round() as i32)
    }

    // Collect occupancy and per-voxel color (last one wins on duplicates).
    // A single map is enough; use keys for adjacency checks.
    let mut voxels: HashMap<IVec3, Color> = HashMap::with_capacity(cubes.len());
    for (p, c) in cubes.into_iter() {
        voxels.insert(key(p), c);
    }

    // Geometry accumulators. Reserve for worst case to avoid reallocations.
    let n = voxels.len();
    let est_faces_per_voxel = if dont_add_internal_faces { 3 } else { 6 }; // heuristic
    let vtx_per_face = 4usize;
    let idx_per_face = 6usize;

    let mut positions: Vec<[f32; 3]> = Vec::with_capacity(n * est_faces_per_voxel * vtx_per_face);
    let mut normals: Vec<[f32; 3]> = Vec::with_capacity(n * est_faces_per_voxel * vtx_per_face);
    let mut indices: Vec<u32> = Vec::with_capacity(n * est_faces_per_voxel * idx_per_face);
    let mut palette_indices: Vec<usize> =
        Vec::with_capacity(n * est_faces_per_voxel * vtx_per_face);
    let mut palette = Palette::new();

    // Face definitions for a unit cube centered at origin (half-size = 0.5)
    // Each face is a quad with 4 vertices in CCW order, viewed from outside.
    #[derive(Clone, Copy)]
    struct Face {
        verts: [[f32; 3]; 4],
        normal: [f32; 3],
        neighbor: IVec3, // integer grid step to the adjacent voxel for this face
    }

    const H: f32 = 0.5;
    const FACES: [Face; 6] = [
        // +X
        Face {
            verts: [[H, -H, -H], [H, H, -H], [H, H, H], [H, -H, H]],
            normal: [1.0, 0.0, 0.0],
            neighbor: IVec3::new(1, 0, 0),
        },
        // -X
        Face {
            verts: [[-H, -H, H], [-H, H, H], [-H, H, -H], [-H, -H, -H]],
            normal: [-1.0, 0.0, 0.0],
            neighbor: IVec3::new(-1, 0, 0),
        },
        // +Y
        Face {
            verts: [[-H, H, H], [H, H, H], [H, H, -H], [-H, H, -H]],
            normal: [0.0, 1.0, 0.0],
            neighbor: IVec3::new(0, 1, 0),
        },
        // -Y
        Face {
            verts: [[-H, -H, -H], [H, -H, -H], [H, -H, H], [-H, -H, H]],
            normal: [0.0, -1.0, 0.0],
            neighbor: IVec3::new(0, -1, 0),
        },
        // +Z
        Face {
            verts: [[-H, -H, H], [H, -H, H], [H, H, H], [-H, H, H]],
            normal: [0.0, 0.0, 1.0],
            neighbor: IVec3::new(0, 0, 1),
        },
        // -Z
        Face {
            verts: [[H, -H, -H], [-H, -H, -H], [-H, H, -H], [H, H, -H]],
            normal: [0.0, 0.0, -1.0],
            neighbor: IVec3::new(0, 0, -1),
        },
    ];

    // Build geometry: for each occupied voxel, optionally add only faces that touch air
    for (&k, &color) in voxels.iter() {
        let palette_index = palette.index_for_color(color);

        let cx = k.x as f32;
        let cy = k.y as f32;
        let cz = k.z as f32;

        for face in FACES.iter() {
            if dont_add_internal_faces {
                let nkey = k + face.neighbor;
                if voxels.contains_key(&nkey) {
                    continue; // cull internal face
                }
            }

            let base = positions.len() as u32;

            // 4 vertices per face
            for v in face.verts {
                positions.push([v[0] + cx, v[1] + cy, v[2] + cz]);
                normals.push(face.normal);
                palette_indices.push(palette_index);
            }

            // Two triangles per quad
            indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }

    // Build UVs from palette indices
    let uvs = build_uvs(&palette_indices, palette.len());

    let mut rng = rand::rng();

    for x in &mut positions {
        x[0] += (rng.random::<f32>() - 0.5) * 0.1;
        x[1] += (rng.random::<f32>() - 0.5) * 0.1;
        x[2] += (rng.random::<f32>() - 0.5) * 0.1;
    }

    // Assemble Bevy mesh
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, Default::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));

    (mesh, palette.into_vec())
}

#[inline]
fn build_uvs(palette_indices: &[usize], palette_len: usize) -> Vec<[f32; 2]> {
    if palette_len == 0 {
        return Vec::new();
    }
    let inv_w = 1.0 / palette_len as f32;
    palette_indices
        .iter()
        .map(|&idx| {
            let u = (idx as f32 + 0.5) * inv_w;
            [u, 0.5]
        })
        .collect()
}

struct Palette {
    entries: Vec<[u8; 4]>,
    lookup: HashMap<[u8; 4], usize>,
}

impl Palette {
    fn new() -> Self {
        Self {
            entries: Vec::new(),
            lookup: HashMap::new(),
        }
    }

    #[inline]
    fn len(&self) -> usize {
        self.entries.len()
    }

    fn into_vec(self) -> Vec<[u8; 4]> {
        self.entries
    }

    #[inline]
    fn index_for_color(&mut self, color: Color) -> usize {
        let rgba = color_to_rgba8(color);
        if let Some(&idx) = self.lookup.get(&rgba) {
            idx
        } else {
            let idx = self.entries.len();
            self.entries.push(rgba);
            self.lookup.insert(rgba, idx);
            idx
        }
    }
}

#[inline]
fn color_to_rgba8(color: Color) -> [u8; 4] {
    let srgba = color.to_srgba();
    [
        float_to_u8(srgba.red),
        float_to_u8(srgba.green),
        float_to_u8(srgba.blue),
        float_to_u8(srgba.alpha),
    ]
}

#[inline]
fn float_to_u8(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u8
}

// use bevy::prelude::*;
// use bevy::mesh::Indices;
// use bevy::render::render_resource::PrimitiveTopology;
// use std::collections::{HashMap, HashSet};

// /// Build a single indexed mesh from many unit cubes positioned at the given centers.
// ///
// /// - Each tuple is `(center, color)` where `center` is the world-space center of a 1x1x1 cube.
// /// - If `dont_add_internal_faces` is `true`, faces shared by adjacent voxels are omitted (only exterior faces are generated).
// ///   When `false`, all cube faces are generated (including internal faces).
// /// - Colors are palette-encoded into UVs (u encodes the palette index; v is constant).
// ///
// /// Returns the merged `Mesh` and the palette entries as RGBA u8 (sRGB, 0-255).
// pub fn create_mesh_from_voxel_positions(
//     cubes: Vec<(Vec3, Color)>,
//     dont_add_internal_faces: bool,
// ) -> (Mesh, Vec<[u8; 4]>) {
//     if cubes.is_empty() {
//         let mesh = Mesh::new(PrimitiveTopology::TriangleList, Default::default());
//         return (mesh, Vec::new());
//     }

//     // Quantize centers to integer grid keys for robust adjacency checks.
//     // We assume provided centers are close to integer coordinates.
//     #[inline]
//     fn key(v: Vec3) -> (i32, i32, i32) {
//         (v.x.round() as i32, v.y.round() as i32, v.z.round() as i32)
//     }

//     // Collect occupancy and per-voxel color (last one wins on duplicates).
//     let mut occupied: HashSet<(i32, i32, i32)> = HashSet::with_capacity(cubes.len());
//     let mut voxel_color: HashMap<(i32, i32, i32), Color> = HashMap::with_capacity(cubes.len());
//     for (p, c) in cubes.into_iter() {
//         let k = key(p);
//         occupied.insert(k);
//         voxel_color.insert(k, c);
//     }

//     // Accumulators
//     let mut positions: Vec<[f32; 3]> = Vec::new();
//     let mut normals: Vec<[f32; 3]> = Vec::new();
//     let mut indices: Vec<u32> = Vec::new();
//     let mut palette_indices: Vec<usize> = Vec::new();
//     let mut palette = Palette::new();

//     // Face definitions for a unit cube centered at origin (half-size = 0.5)
//     // Each face is a quad with 4 vertices in CCW order, viewed from outside.
//     #[derive(Clone, Copy)]
//     struct Face {
//         // Offsets from center for the 4 vertices
//         verts: [[f32; 3]; 4],
//         normal: [f32; 3],
//         // Neighbor offset (integer grid) for adjacency test
//         neighbor: (i32, i32, i32),
//     }

//     const H: f32 = 0.5;
//     const FACES: [Face; 6] = [
//         // +X
//         Face {
//             verts: [
//                 [ H, -H, -H],
//                 [ H,  H, -H],
//                 [ H,  H,  H],
//                 [ H, -H,  H],
//             ],
//             normal: [1.0, 0.0, 0.0],
//             neighbor: (1, 0, 0),
//         },
//         // -X
//         Face {
//             verts: [
//                 [-H, -H,  H],
//                 [-H,  H,  H],
//                 [-H,  H, -H],
//                 [-H, -H, -H],
//             ],
//             normal: [-1.0, 0.0, 0.0],
//             neighbor: (-1, 0, 0),
//         },
//         // +Y
//         Face {
//             verts: [
//                 [-H,  H,  H],
//                 [ H,  H,  H],
//                 [ H,  H, -H],
//                 [-H,  H, -H],
//             ],
//             normal: [0.0, 1.0, 0.0],
//             neighbor: (0, 1, 0),
//         },
//         // -Y
//         Face {
//             verts: [
//                 [-H, -H, -H],
//                 [ H, -H, -H],
//                 [ H, -H,  H],
//                 [-H, -H,  H],
//             ],
//             normal: [0.0, -1.0, 0.0],
//             neighbor: (0, -1, 0),
//         },
//         // +Z
//         Face {
//             verts: [
//                 [-H, -H,  H],
//                 [ H, -H,  H],
//                 [ H,  H,  H],
//                 [-H,  H,  H],
//             ],
//             normal: [0.0, 0.0, 1.0],
//             neighbor: (0, 0, 1),
//         },
//         // -Z
//         Face {
//             verts: [
//                 [ H, -H, -H],
//                 [-H, -H, -H],
//                 [-H,  H, -H],
//                 [ H,  H, -H],
//             ],
//             normal: [0.0, 0.0, -1.0],
//             neighbor: (0, 0, -1),
//         },
//     ];

//     // Build geometry: for each occupied voxel, optionally add only faces that touch air
//     for (&k, &color) in voxel_color.iter() {
//         let (x, y, z) = k;
//         let cx = x as f32;
//         let cy = y as f32;
//         let cz = z as f32;

//         // Determine palette index once per voxel; all vertices of this voxel share it
//         let palette_index = palette.index_for_color(color);

//         for face in FACES.iter() {
//             let nx = x + face.neighbor.0;
//             let ny = y + face.neighbor.1;
//             let nz = z + face.neighbor.2;
//             if dont_add_internal_faces && occupied.contains(&(nx, ny, nz)) {
//                 continue; // internal face; skip when culling is enabled
//             }

//             let base = positions.len() as u32;
//             // Add 4 vertices
//             for v in face.verts.iter() {
//                 positions.push([v[0] + cx, v[1] + cy, v[2] + cz]);
//                 normals.push(face.normal);
//                 palette_indices.push(palette_index);
//             }

//             // Two triangles: (0,1,2) and (0,2,3)
//             indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
//         }
//     }

//     // Build UVs from palette indices
//     let uvs = build_uvs(&palette_indices, palette.len());

//     // Assemble Bevy mesh
//     let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, Default::default());
//     mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
//     mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
//     mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
//     mesh.insert_indices(Indices::U32(indices));
//     (mesh, palette.into_vec())
// }

// fn build_uvs(palette_indices: &[usize], palette_len: usize) -> Vec<[f32; 2]> {
//     if palette_len == 0 {
//         return Vec::new();
//     }
//     let w = palette_len as f32;
//     palette_indices
//         .iter()
//         .map(|&idx| {
//             let u = (idx as f32 + 0.5) / w;
//             [u, 0.5]
//         })
//         .collect()
// }

// struct Palette {
//     entries: Vec<[u8; 4]>,
//     lookup: HashMap<[u8; 4], usize>,
// }

// impl Palette {
//     fn new() -> Self {
//         Self {
//             entries: Vec::new(),
//             lookup: HashMap::new(),
//         }
//     }

//     fn len(&self) -> usize {
//         self.entries.len()
//     }

//     fn into_vec(self) -> Vec<[u8; 4]> {
//         self.entries
//     }

//     fn index_for_color(&mut self, color: Color) -> usize {
//         let rgba = color_to_rgba8(color);
//         if let Some(&idx) = self.lookup.get(&rgba) {
//             idx
//         } else {
//             let idx = self.entries.len();
//             self.entries.push(rgba);
//             self.lookup.insert(rgba, idx);
//             idx
//         }
//     }
// }

// fn color_to_rgba8(color: Color) -> [u8; 4] {
//     let srgba = color.to_srgba();
//     [
//         float_to_u8(srgba.red),
//         float_to_u8(srgba.green),
//         float_to_u8(srgba.blue),
//         float_to_u8(srgba.alpha),
//     ]
// }

// fn float_to_u8(value: f32) -> u8 {
//     (value.clamp(0.0, 1.0) * 255.0).round() as u8
// }
