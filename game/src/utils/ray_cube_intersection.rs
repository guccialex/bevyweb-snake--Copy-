use bevy::prelude::*;

/// Result of a ray-cube intersection test
#[derive(Debug, Clone, Copy)]
pub struct RayCubeHit {
    /// Distance along the ray where the hit occurred
    pub distance: f32,
    /// Point where the ray hit the cube
    pub point: Vec3,
    /// Normal of the face that was hit
    pub normal: Vec3,
}

/// Test if a ray intersects a 1x1x1 axis-aligned cube centered at `cube_position`.
///
/// Returns Some(hit) if the ray intersects, with the distance, point, and normal.
/// The normal indicates which face was hit (useful for Minecraft-style placement).
pub fn ray_intersects_cube(
    ray_origin: Vec3,
    ray_direction: Vec3,
    cube_position: Vec3,
) -> Option<RayCubeHit> {
    // Calculate the cube's AABB bounds (axis-aligned bounding box)
    let cube_min = cube_position - Vec3::splat(0.5);
    let cube_max = cube_position + Vec3::splat(0.5);

    // Ray-AABB intersection using the slab method
    let inv_dir = Vec3::new(
        1.0 / ray_direction.x,
        1.0 / ray_direction.y,
        1.0 / ray_direction.z,
    );

    let t1 = (cube_min - ray_origin) * inv_dir;
    let t2 = (cube_max - ray_origin) * inv_dir;

    let tmin = t1.min(t2);
    let tmax = t1.max(t2);

    let t_near = tmin.x.max(tmin.y).max(tmin.z);
    let t_far = tmax.x.min(tmax.y).min(tmax.z);

    // No intersection if t_far < 0 (cube is behind ray) or t_near > t_far (ray misses cube)
    if t_far < 0.0 || t_near > t_far {
        return None;
    }

    // Use t_near (first intersection point)
    let t = if t_near < 0.0 { t_far } else { t_near };

    // Calculate hit point
    let hit_point = ray_origin + ray_direction * t;

    // Determine which face was hit by checking which component of tmin was the maximum
    let normal = calculate_hit_normal(hit_point, cube_position, tmin, t_near);

    Some(RayCubeHit {
        distance: t,
        point: hit_point,
        normal,
    })
}

/// Calculate the normal of the face that was hit.
/// This determines which side of the cube the ray entered through.
fn calculate_hit_normal(hit_point: Vec3, cube_center: Vec3, tmin: Vec3, t_near: f32) -> Vec3 {
    const EPSILON: f32 = 0.0001;

    // Find which axis had the maximum tmin value (that's the face we hit)
    if (tmin.x - t_near).abs() < EPSILON {
        // Hit on X face
        Vec3::new(
            if hit_point.x < cube_center.x {
                -1.0
            } else {
                1.0
            },
            0.0,
            0.0,
        )
    } else if (tmin.y - t_near).abs() < EPSILON {
        // Hit on Y face
        Vec3::new(
            0.0,
            if hit_point.y < cube_center.y {
                -1.0
            } else {
                1.0
            },
            0.0,
        )
    } else {
        // Hit on Z face
        Vec3::new(
            0.0,
            0.0,
            if hit_point.z < cube_center.z {
                -1.0
            } else {
                1.0
            },
        )
    }
}

/// Find the nearest cube that a ray intersects from a collection of cube positions.
///
/// Returns the hit information and the entity of the cube that was hit.
pub fn find_nearest_cube_intersection<'a>(
    ray_origin: Vec3,
    ray_direction: Vec3,
    cubes: impl Iterator<Item = (Entity, Vec3)>,
) -> Option<(Entity, RayCubeHit)> {
    cubes
        .filter_map(|(entity, position)| {
            ray_intersects_cube(ray_origin, ray_direction, position).map(|hit| (entity, hit))
        })
        .min_by(|(_, hit_a), (_, hit_b)| {
            hit_a
                .distance
                .partial_cmp(&hit_b.distance)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
}

/// Calculate the snapped placement position for Minecraft-style block placement.
///
/// Given a ray hit on a cube, this returns the position where a new block should be placed
/// (adjacent to the hit face).
pub fn calculate_placement_position(hit: &RayCubeHit) -> Vec3 {
    let offset_point = hit.point + hit.normal * 0.5;
    Vec3::new(
        offset_point.x.round(),
        offset_point.y.round(),
        offset_point.z.round(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ray_hits_cube_from_front() {
        let ray_origin = Vec3::new(0.0, 0.0, -5.0);
        let ray_direction = Vec3::new(0.0, 0.0, 1.0);
        let cube_position = Vec3::ZERO;

        let hit = ray_intersects_cube(ray_origin, ray_direction, cube_position);
        assert!(hit.is_some());

        let hit = hit.unwrap();
        assert!((hit.normal.z - (-1.0)).abs() < 0.001);
    }

    #[test]
    fn test_ray_misses_cube() {
        let ray_origin = Vec3::new(10.0, 0.0, -5.0);
        let ray_direction = Vec3::new(0.0, 0.0, 1.0);
        let cube_position = Vec3::ZERO;

        let hit = ray_intersects_cube(ray_origin, ray_direction, cube_position);
        assert!(hit.is_none());
    }

    #[test]
    fn test_placement_position() {
        // Hit the top face of a cube at origin
        let hit = RayCubeHit {
            distance: 5.0,
            point: Vec3::new(0.0, 0.5, 0.0),
            normal: Vec3::new(0.0, 1.0, 0.0),
        };

        let placement = calculate_placement_position(&hit);
        assert_eq!(placement, Vec3::new(0.0, 1.0, 0.0));
    }
}
