use bevy::prelude::*;

/// A collision shape component that can detect if a point or transform is within its bounds.
/// Can represent either multiple cubes or a single sphere.
#[derive(Component, Clone, Debug)]
#[require(Visibility)]
pub enum Collider {
    /// Multiple cube colliders, each with its own relative transform and size
    Cubes { cubes: Vec<(Transform, Vec3)> },
    /// A single sphere collider with a relative transform and radius
    Sphere { transform: Transform, radius: f32 },
}

impl Default for Collider {
    fn default() -> Self {
        Self::Cubes {
            cubes: vec![(Transform::default(), Vec3::splat(3.0))],
        }
    }
}

impl Collider {
    /// Creates a single cube collider at the origin with the specified size.
    pub fn single_cube(size: Vec3) -> Self {
        Self::Cubes {
            cubes: vec![(Transform::default(), size)],
        }
    }

    /// Creates a single cube collider with a relative transform and size.
    pub fn cube_at(transform: Transform, size: Vec3) -> Self {
        Self::Cubes {
            cubes: vec![(transform, size)],
        }
    }

    /// Creates a sphere collider at the origin with the specified radius.
    pub fn single_sphere(radius: f32) -> Self {
        Self::Sphere {
            transform: Transform::default(),
            radius,
        }
    }

    /// Creates a sphere collider with a relative transform and radius.
    pub fn sphere_at(transform: Transform, radius: f32) -> Self {
        Self::Sphere { transform, radius }
    }

    /// Creates a collider with multiple cubes.
    pub fn from_cubes(cubes: Vec<(Transform, Vec3)>) -> Self {
        Self::Cubes { cubes }
    }

    /// Adds a cube to this collider. Only works if this is a Cubes variant.
    /// If called on a Sphere variant, this will convert it to Cubes with the new cube.
    pub fn add_cube(mut self, transform: Transform, size: Vec3) -> Self {
        match &mut self {
            Self::Cubes { cubes } => {
                cubes.push((transform, size));
                self
            }
            Self::Sphere { .. } => {
                // Convert sphere to cubes and add the new cube
                Self::Cubes {
                    cubes: vec![(transform, size)],
                }
            }
        }
    }

    /// Creates four 1x1x1 cube colliders positioned around the origin on the XZ plane.
    /// Centers are at +/-1.0 on X and Z axes.
    pub fn four_sides_around() -> Self {
        let size = Vec3::ONE;
        let offsets = [
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(-1.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(0.0, 0.0, -1.0),
        ];

        let cubes: Vec<(Transform, Vec3)> = offsets
            .iter()
            .map(|&offset| (Transform::from_translation(offset), size))
            .collect();

        Self::from_cubes(cubes)
    }

    /// Creates six 1x1x1 cube colliders positioned around the origin on all axis directions.
    /// Centers are at +/-1.0 on each axis.
    pub fn six_sides_around() -> Self {
        let size = Vec3::ONE;
        let offsets = [
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(-1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, -1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(0.0, 0.0, -1.0),
        ];

        let cubes: Vec<(Transform, Vec3)> = offsets
            .iter()
            .map(|&offset| (Transform::from_translation(offset), size))
            .collect();

        Self::from_cubes(cubes)
    }

    /// Returns mesh handles and transforms for visualizing this collider.
    /// This is used by the appearance system to create debug visualization.
    pub fn get_meshes(&self, meshes: &mut Assets<Mesh>) -> Vec<(Handle<Mesh>, Transform)> {
        match self {
            Self::Cubes { cubes } => cubes
                .iter()
                .map(|(transform, size)| {
                    let mesh = meshes.add(Cuboid::new(size.x, size.y, size.z));
                    (mesh, *transform)
                })
                .collect(),
            Self::Sphere { transform, radius } => {
                let mesh = meshes.add(Sphere::new(*radius));
                vec![(mesh, *transform)]
            }
        }
    }

    /// Checks if the given position is contained within this collider.
    pub fn contains_position(&self, parent_transform: &Transform, target_position: Vec3) -> bool {
        match self {
            Self::Cubes { cubes } => cubes.iter().any(|(relative_transform, size)| {
                let center = parent_transform
                    .mul_transform(*relative_transform)
                    .translation;
                let half = *size * 0.5;
                let min = center - half;
                let max = center + half;
                target_position.cmpge(min).all() && target_position.cmple(max).all()
            }),
            Self::Sphere { transform, radius } => {
                let center = parent_transform.mul_transform(*transform).translation;
                center.distance(target_position) <= *radius
            }
        }
    }

    /// Checks if the given transform's position is contained within this collider.
    pub fn contains_transform(
        &self,
        parent_transform: &Transform,
        target_transform: &Transform,
    ) -> bool {
        self.contains_position(parent_transform, target_transform.translation)
    }
}
