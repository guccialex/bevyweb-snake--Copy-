use crate::utils::NarrowCell;
use bevy::math::Affine3A;
use bevy::mesh::{Indices, Mesh, VertexAttributeValues};
use bevy::pbr::{MeshMaterial3d, StandardMaterial};
use bevy::prelude::*;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct ColoredPoint {
    pub position: Vec3,
    pub color: Color,
}

impl ColoredPoint {
    pub fn merge_to_cells(points: &[ColoredPoint]) -> Vec<(NarrowCell, Color)> {
        let mut accum: HashMap<NarrowCell, (f32, f32, f32, f32, u32)> = HashMap::new();
        for p in points.iter() {
            let cell = NarrowCell::from_position(p.position);
            let s: Srgba = p.color.into();
            let entry = accum.entry(cell).or_insert((0.0, 0.0, 0.0, 0.0, 0));
            entry.0 += s.red;
            entry.1 += s.green;
            entry.2 += s.blue;
            entry.3 += s.alpha;
            entry.4 += 1;
        }

        let mut out: Vec<(NarrowCell, Color)> = Vec::with_capacity(accum.len());
        for (cell, (r, g, b, a, n)) in accum.into_iter() {
            let inv = 1.0 / (n as f32).max(1.0);
            out.push((cell, Color::srgba(r * inv, g * inv, b * inv, a * inv)));
        }

        out.sort_by_key(|(c, _)| (c.x(), c.y(), c.z()));
        out
    }

    pub fn merge_positions_and_colors_to_cells(
        positions: &[Vec3],
        colors: &[Color],
    ) -> Vec<(NarrowCell, Color)> {
        let len = positions.len().min(colors.len());
        let mut tmp: Vec<ColoredPoint> = Vec::with_capacity(len);
        for i in 0..len {
            tmp.push(ColoredPoint {
                position: positions[i],
                color: colors[i],
            });
        }
        ColoredPoint::merge_to_cells(&tmp)
    }
}

/// Build a colored point cloud from a set of mesh/material/transform entries.
pub fn build_pointcloud_from_components(
    world: &World,
    entries: &[(Mesh3d, MeshMaterial3d<StandardMaterial>, GlobalTransform)],
) -> Vec<ColoredPoint> {
    let meshes = world.resource::<Assets<Mesh>>();
    let materials = world.resource::<Assets<StandardMaterial>>();

    let mut out: Vec<ColoredPoint> = Vec::new();

    for (mesh3d, mat, xform) in entries.iter() {
        let Some(mesh) = meshes.get(&mesh3d.0) else {
            continue;
        };
        let Some(material) = materials.get(&mat.0) else {
            continue;
        };

        let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            continue;
        };

        // Try to read vertex colors if present (Float32x4 or Uint8x4 normalized)
        let vcols_f32x4 = match mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
            Some(VertexAttributeValues::Float32x4(c)) => Some(c),
            Some(VertexAttributeValues::Uint8x4(_)) => None,
            _ => None,
        };
        let vcols_u8x4 = match mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
            Some(VertexAttributeValues::Uint8x4(c)) => Some(c),
            _ => None,
        };

        let fallback = material.base_color;
        let affine = xform.affine();

        // 1) Keep original vertex sampling (helps corners/edges)
        for (i, p) in positions.iter().enumerate() {
            let pos = affine.transform_point3(Vec3::new(p[0], p[1], p[2]));
            let color = if let Some(cols) = vcols_f32x4 {
                if i < cols.len() {
                    let c = cols[i];
                    Color::srgba(c[0], c[1], c[2], c[3])
                } else {
                    fallback
                }
            } else if let Some(cols) = vcols_u8x4 {
                if i < cols.len() {
                    let c = cols[i];
                    Color::srgba(
                        c[0] as f32 / 255.0,
                        c[1] as f32 / 255.0,
                        c[2] as f32 / 255.0,
                        c[3] as f32 / 255.0,
                    )
                } else {
                    fallback
                }
            } else {
                fallback
            };

            out.push(ColoredPoint {
                position: pos,
                color,
            });
        }

        // 2) Sample faces to fill gaps between vertices
        const FACE_SAMPLE_SPACING: f32 = 0.75;

        // Prepare index buffer as triangles
        let indices: Option<Vec<u32>> = match mesh.indices() {
            Some(Indices::U16(ind)) => Some(ind.iter().map(|&x| x as u32).collect()),
            Some(Indices::U32(ind)) => Some(ind.clone()),
            None => None,
        };

        // Helper to fetch and interpolate vertex color
        let get_vertex_color = |idx: usize| -> Color {
            if let Some(cols) = vcols_f32x4 {
                if idx < cols.len() {
                    let c = cols[idx];
                    return Color::srgba(c[0], c[1], c[2], c[3]);
                }
            } else if let Some(cols) = vcols_u8x4 {
                if idx < cols.len() {
                    let c = cols[idx];
                    return Color::srgba(
                        c[0] as f32 / 255.0,
                        c[1] as f32 / 255.0,
                        c[2] as f32 / 255.0,
                        c[3] as f32 / 255.0,
                    );
                }
            }
            fallback
        };

        // Iterate triangles either from indices or from raw vertex triplets
        if let Some(idxs) = &indices {
            for tri in idxs.chunks(3) {
                if tri.len() < 3 {
                    continue;
                }
                let i0 = tri[0] as usize;
                let i1 = tri[1] as usize;
                let i2 = tri[2] as usize;
                if i0 >= positions.len() || i1 >= positions.len() || i2 >= positions.len() {
                    continue;
                }
                let c0 = get_vertex_color(i0);
                let c1 = get_vertex_color(i1);
                let c2 = get_vertex_color(i2);
                sample_triangle(
                    &mut out,
                    positions[i0],
                    positions[i1],
                    positions[i2],
                    &affine,
                    c0,
                    c1,
                    c2,
                );
            }
        } else {
            for tri in positions.chunks(3) {
                if tri.len() < 3 {
                    break;
                }
                let c0 = get_vertex_color(0);
                let c1 = get_vertex_color(1);
                let c2 = get_vertex_color(2);
                sample_triangle(&mut out, tri[0], tri[1], tri[2], &affine, c0, c1, c2);
            }
        }
    }

    out
}

fn sample_triangle(
    out: &mut Vec<ColoredPoint>,
    p0: [f32; 3],
    p1: [f32; 3],
    p2: [f32; 3],
    affine: &Affine3A,
    c0: Color,
    c1: Color,
    c2: Color,
) {
    const FACE_SAMPLE_SPACING: f32 = 0.75;

    let v0 = affine.transform_point3(Vec3::new(p0[0], p0[1], p0[2]));
    let v1 = affine.transform_point3(Vec3::new(p1[0], p1[1], p1[2]));
    let v2 = affine.transform_point3(Vec3::new(p2[0], p2[1], p2[2]));

    let e01 = v1 - v0;
    let e02 = v2 - v0;
    let len01 = e01.length();
    let len02 = e02.length();
    let n01 = (len01 / FACE_SAMPLE_SPACING).ceil().max(1.0) as i32;
    let n02 = (len02 / FACE_SAMPLE_SPACING).ceil().max(1.0) as i32;

    for i in 0..=n01 {
        for j in 0..=n02 {
            let s = i as f32 / n01 as f32;
            let t = j as f32 / n02 as f32;
            if s + t > 1.0 {
                continue;
            }

            let is_vertex = (i == 0 && j == 0) || (i == n01 && j == 0) || (i == 0 && j == n02);
            if is_vertex {
                continue;
            }

            let pos = v0 + s * e01 + t * e02;

            let w0 = 1.0 - s - t;
            let w1 = s;
            let w2 = t;
            let srgb0: Srgba = c0.into();
            let srgb1: Srgba = c1.into();
            let srgb2: Srgba = c2.into();
            let color = Color::srgba(
                srgb0.red * w0 + srgb1.red * w1 + srgb2.red * w2,
                srgb0.green * w0 + srgb1.green * w1 + srgb2.green * w2,
                srgb0.blue * w0 + srgb1.blue * w1 + srgb2.blue * w2,
                srgb0.alpha * w0 + srgb1.alpha * w1 + srgb2.alpha * w2,
            );
            out.push(ColoredPoint {
                position: pos,
                color,
            });
        }
    }
}
