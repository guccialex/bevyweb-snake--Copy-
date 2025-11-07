use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;

#[derive(Resource, Debug, Clone, Copy)]
pub struct FogActive(pub bool);

pub fn fog_plugin(app: &mut App) {
    app.insert_resource(FogActive(false))
        .add_systems(Update, apply_fog_to_cameras);
}

fn apply_fog_to_cameras(
    fog_active: Res<FogActive>,
    mut commands: Commands,
    mut cams: Query<(Entity, Option<&DistanceFog>), With<Camera3d>>,
) {
    let enable = fog_active.0;
    for (entity, existing) in cams.iter_mut() {
        match (enable, existing.is_some()) {
            (true, false) => {
                commands.entity(entity).insert(DistanceFog {
                    color: Color::srgb(1., 1., 1.),
                    //falloff: FogFalloff::Exponential { density: 0.01 },
                    falloff: FogFalloff::Linear {
                        start: 0.0,
                        end: 500.0,
                    },
                    ..Default::default()
                });
            }
            (false, true) => {
                commands.entity(entity).remove::<DistanceFog>();
            }
            _ => {}
        }
    }
}
