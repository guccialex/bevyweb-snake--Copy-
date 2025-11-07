use super::*;

use std::collections::HashSet;

use utils::voxels::*;

fn get_points_for_cool_branch() -> Vec<Vec3> {
    // Deterministic RNG so the scene is stable between runs.
    let mut rng = StdRng::seed_from_u64(123);

    // Collect unique voxel positions for the full "tree" so we don't spawn duplicates.
    let mut all_voxel_points: HashSet<utils::NarrowCell> = HashSet::new();

    let grid_size = 20.0;
    let jiggle_amount = 30.0;

    // Build several spline branches arranged in a small grid.
    for x in -2..=2 {
        for z in -2..=2 {
            let mut points = Vec::new();

            for y in 0..10 {
                let x = x as f32 * grid_size;
                let z = z as f32 * grid_size - grid_size;
                let y = y as f32 * grid_size;

                points.push(Vec3::new(
                    x + rng.random_range(-jiggle_amount..jiggle_amount),
                    y + rng.random_range(-jiggle_amount..jiggle_amount) * 2.0,
                    z + rng.random_range(-jiggle_amount..jiggle_amount),
                ));
            }

            // Convert the spline to voxel positions along a tapered branch.
            let voxel_points = utils::voxels::get_branch_from_points(points, 100, -2.0, 8.0, 0.5);

            all_voxel_points.extend(voxel_points);
        }
    }

    // Remove interior voxels so we only keep surface cells before converting to Vec3.
    let surface_voxels = utils::voxels::cull_interior_voxels(all_voxel_points);

    // Map voxel positions to their world-space centers as Vec3.
    let points: Vec<Vec3> = surface_voxels.into_iter().map(|v| v.to_vec3()).collect();

    info!("total number of tree {} points", points.len());

    points
}

#[derive(Debug)]
pub struct TreeScene;

impl Scene for TreeScene {
    fn get_endpoint(&self) -> Transform {
        Transform::from_xyz(0.0, 0.0, 10.0)
    }

    fn spawn_as_child(&self, world: &mut World, parent: Entity) {
        // Deterministic RNG so tree decorations are stable between runs.
        let mut rng = StdRng::seed_from_u64(123);

        with_system_states!(
            world,
            using(Commands, ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
            |(mut commands, mut meshes, mut materials)| {
                commands.entity(parent).with_children(|parent| {
                    // Generate positions to spawn walls that form the tree.
                    let points = get_points_for_cool_branch();

                    for point in points {
                        // Snap to voxel centers to avoid sub-voxel jitter.
                        let position = point.round();

                        let mut entity_builder =
                            parent.spawn((Transform::from_translation(position), Wall));

                        // Randomly mark some as scalable for variety.
                        if rng.random_bool(0.999) {
                            entity_builder.insert(Scalable);
                        }
                    }
                });
            }
        );
    }
}
