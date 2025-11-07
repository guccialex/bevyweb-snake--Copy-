use bevy::pbr::{MeshMaterial3d, StandardMaterial};
use bevy::prelude::*;

/// Collect all mesh-material-transform entries under a scene root.
pub fn collect_mesh_entries(
    world: &World,
    root: Entity,
) -> Vec<(Mesh3d, MeshMaterial3d<StandardMaterial>, GlobalTransform)> {
    let mut out = Vec::new();
    let mut stack = vec![root];
    while let Some(e) = stack.pop() {
        if let (Some(mesh3d), Some(mat), Some(xform)) = (
            world.get::<Mesh3d>(e),
            world.get::<MeshMaterial3d<StandardMaterial>>(e),
            world.get::<GlobalTransform>(e),
        ) {
            out.push((mesh3d.clone(), mat.clone(), xform.clone()));
        }
        if let Some(children) = world.get::<Children>(e) {
            for child in children.iter() {
                stack.push(child);
            }
        }
    }
    out
}
