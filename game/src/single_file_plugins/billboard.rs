use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;

#[derive(Component)]
#[relationship_target(relationship = BillBoardOf)]
pub struct BillBoards(Vec<Entity>);
impl BillBoards {
    pub fn get_billboards(&self) -> &Vec<Entity> {
        &self.0
    }
}

#[derive(Component)]
#[relationship(relationship_target = BillBoards)]
pub struct BillBoardOf {
    #[relationship]
    pub target: Entity,
    pub offset: Vec3,
}

pub fn billboard_plugin(app: &mut App) {
    app
        //.add_systems(Update, spawn_billboards)
        .add_systems(
            PostUpdate,
            maintain_billboard_positions.after(TransformSystems::Propagate),
        );
}

/// Keeps each billboard positioned at its target's position plus the offset.
fn maintain_billboard_positions(
    mut billboards: Query<(&BillBoardOf, &mut Transform)>,
    globals: Query<&GlobalTransform>,
    cameras: Query<&GlobalTransform, With<Camera3d>>,
) {
    // Use the first available camera
    let camera_gt = if let Some(gt) = cameras.iter().next() {
        gt
    } else {
        return;
    };

    for (billboard, mut transform) in billboards.iter_mut() {
        if let Ok(target_gt) = globals.get(billboard.target) {
            let target_translation = target_gt.translation();

            // keep above the target
            transform.translation = target_translation + billboard.offset;

            // face the camera around the global Y axis only (no pitch/roll)
            let cam_pos = camera_gt.translation();
            let to_cam = cam_pos - transform.translation;
            // project onto XZ plane to avoid tilting up/down
            let mut flat = Vec3::new(to_cam.x, 0.0, to_cam.z);
            if flat.length_squared() > 1e-6 {
                flat = flat.normalize();
                // compute yaw to face camera on XZ plane
                let yaw = flat.z.atan2(flat.x); // angle from +X toward +Z
                                                // Bevy looks along -Z for forward by default; rotate so -Z faces camera
                let facing = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2 - yaw);
                // preserve any needed uprightness (no pitch/roll)
                transform.rotation = facing;
            }
        }
    }
}
