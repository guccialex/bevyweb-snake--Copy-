use std::collections::HashSet;

use super::NarrowCell;
use bevy::prelude::*;

/// Return only the voxels that touch air on at least one of the
/// six axis-aligned faces (+X, −X, +Y, −Y, +Z, −Z).
///
/// `voxels` can be any iterator over NarrowCell – Vec, slice, HashSet, etc.
pub fn cull_interior_voxels<I>(voxels: I) -> Vec<NarrowCell>
where
    I: IntoIterator<Item = NarrowCell>,
{
    // Copy input into a fast-lookup set
    let voxel_set: HashSet<NarrowCell> = voxels.into_iter().collect();

    // -------------- 2. keep only non-interior cells ------------------
    // A voxel is considered "interior" ONLY when it has neighbors on ALL sides
    // along every axis (i.e., both +X and -X, both +Y and -Y, and both +Z and -Z).
    // Only such fully enclosed voxels are culled.
    voxel_set
        .iter()
        .copied()
        .filter(|v| {
            let enclosed = v.neighbors6().into_iter().all(|n| voxel_set.contains(&n));
            !enclosed
        })
        .collect()
}

pub fn get_branch_from_points(
    positions: Vec<Vec3>,
    samples_per_segment: usize,
    tension: f32,
    thickness_start: f32,
    thickness_end: f32,
) -> HashSet<NarrowCell> {
    let spline_points = make_spline(positions, samples_per_segment, tension);

    let voxel_points =
        make_3d_tapered_from_spline_points(spline_points, thickness_start, thickness_end);

    voxel_points.into_iter().collect()
}

/// Turn a poly-line (`spline_points`) into a solid voxel tube whose
/// radius varies from `thickness_start` (at the first point) to
/// `thickness_end` (at the last point).
///
/// Returns the world-space centre of every cube that must be spawned.
fn make_3d_tapered_from_spline_points(
    spline_points: Vec<Vec3>,
    thickness_start: f32,
    thickness_end: f32,
) -> Vec<NarrowCell> {
    let n = spline_points.len();
    if n == 0 {
        return Vec::new();
    }
    if n == 1 {
        // Single sphere
        return solid_sphere_voxels(spline_points[0], thickness_start.max(thickness_end));
    }

    let mut voxels: HashSet<NarrowCell> = HashSet::new();

    for (i, p) in spline_points.into_iter().enumerate() {
        // Linear radius interpolation along the centre-line
        let t = i as f32 / (n as f32 - 1.0);
        let radius = thickness_start + (thickness_end - thickness_start) * t;
        let v_radius = radius.ceil() as i32;
        let r2_vox = radius * radius;

        let centre_ix = NarrowCell::from_vec3(p);

        for dx in -v_radius..=v_radius {
            for dy in -v_radius..=v_radius {
                for dz in -v_radius..=v_radius {
                    let d2 = (dx * dx + dy * dy + dz * dz) as f32;
                    if d2 <= r2_vox {
                        voxels.insert(NarrowCell::new(
                            centre_ix.x() + dx,
                            centre_ix.y() + dy,
                            centre_ix.z() + dz,
                        ));
                    }
                }
            }
        }
    }

    // Convert set to a Vec
    voxels.into_iter().collect()
}

//--------------------------------------------------------------------//
// Helper for the degenerate “single point” case
//--------------------------------------------------------------------//
fn solid_sphere_voxels(centre: Vec3, radius: f32) -> Vec<NarrowCell> {
    let mut voxels = Vec::new();
    let v_radius = radius.ceil() as i32;
    let centre_ix = NarrowCell::from_vec3(centre);
    let r2_vox = radius * radius;
    for dx in -v_radius..=v_radius {
        for dy in -v_radius..=v_radius {
            for dz in -v_radius..=v_radius {
                let d2 = (dx * dx + dy * dy + dz * dz) as f32;
                if d2 <= r2_vox {
                    voxels.push(NarrowCell::new(
                        centre_ix.x() + dx,
                        centre_ix.y() + dy,
                        centre_ix.z() + dz,
                    ));
                }
            }
        }
    }
    voxels
}

/// Build a smooth poly-line that passes through every control point.
///
/// `samples_per_segment` – detail level (≥ 1)  
/// `tension`             – −1.0 … 1.0
fn make_spline(mut positions: Vec<Vec3>, samples_per_segment: usize, tension: f32) -> Vec<Vec3> {
    assert!(samples_per_segment > 0, "need at least 1 sample / segment");

    if positions.len() <= 1 {
        return positions;
    }

    // Pad ends so we always have P0 and P3
    let first = *positions.first().unwrap();
    let last = *positions.last().unwrap();
    positions.insert(0, first);
    positions.push(last);

    let mut out = Vec::with_capacity(positions.len() * (samples_per_segment + 1));

    for i in 1..positions.len() - 2 {
        let p0 = positions[i - 1];
        let p1 = positions[i];
        let p2 = positions[i + 1];
        let p3 = positions[i + 2];

        for step in 0..=samples_per_segment {
            if i > 1 && step == 0 {
                continue; // avoid duplicate points
            }

            let t = step as f32 / samples_per_segment as f32;
            out.push(catmull_rom_tension(p0, p1, p2, p3, t, tension));
        }
    }

    out
}

/// Cardinal-spline / Catmull-Rom evaluator with arbitrary tension.
///   tension = 0     → Catmull-Rom (the usual)
///   tension = 1     → straight poly-line
///   tension < 0     → exaggerated “sag”, more curvy
#[inline]
fn catmull_rom_tension(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, t: f32, tension: f32) -> Vec3 {
    // Convert to cubic Hermite form: position + tangent · f(t)
    let t2 = t * t;
    let t3 = t2 * t;

    // Cardinal tangents
    let m1 = (1.0 - tension) * 0.5 * (p2 - p0);
    let m2 = (1.0 - tension) * 0.5 * (p3 - p1);

    let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
    let h10 = t3 - 2.0 * t2 + t;
    let h01 = -2.0 * t3 + 3.0 * t2;
    let h11 = t3 - t2;

    h00 * p1 + h10 * m1 + h01 * p2 + h11 * m2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn narrowcell_neighbors6_count_and_uniqueness() {
        let v = NarrowCell::new(0, 0, 0);
        let n = v.neighbors6();
        assert_eq!(n.len(), 6);
        let set: HashSet<NarrowCell> = n.into_iter().collect();
        assert_eq!(set.len(), 6);
    }

    #[test]
    fn cull_interior_removes_only_fully_enclosed_voxel() {
        // Build a 3x3x3 solid cube centered at origin. Only the center (0,0,0) is fully enclosed.
        let mut voxels = Vec::new();
        for x in -1..=1 {
            for y in -1..=1 {
                for z in -1..=1 {
                    voxels.push(NarrowCell::new(x, y, z));
                }
            }
        }
        let culled = cull_interior_voxels(voxels);
        let culled_set: HashSet<NarrowCell> = culled.into_iter().collect();

        // Center should be removed (it is fully enclosed).
        assert!(!culled_set.contains(&NarrowCell::new(0, 0, 0)));

        // Any face voxel should remain (touches air on at least one side).
        assert!(culled_set.contains(&NarrowCell::new(1, 0, 0)));
        assert!(culled_set.contains(&NarrowCell::new(0, 1, 0)));
        assert!(culled_set.contains(&NarrowCell::new(0, 0, 1)));
    }

    #[test]
    fn solid_sphere_includes_center() {
        let center = Vec3::ZERO;
        let vox = solid_sphere_voxels(center, 0.49); // should include just the center voxel
        let set: HashSet<NarrowCell> = vox.into_iter().collect();
        assert!(set.contains(&NarrowCell::new(0, 0, 0)));
    }

    #[test]
    fn from_into_vec3_roundtrip() {
        let v = NarrowCell::new(-3, 2, 5);
        let world: Vec3 = v.into();
        let v2: NarrowCell = world.into();
        assert_eq!(v, v2);
    }
}
