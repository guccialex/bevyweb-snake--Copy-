use crate::appearance::my_appearance_handles::MyAppearanceHandles;
use crate::appearance::BlockAppearance;
use crate::*;
use bevy::prelude::*;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

#[derive(Component, Default)]
pub struct CreateDebugSceneOriginAppearance;

pub fn attach_debug_scene_origin_appearance(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    entities: Query<Entity, With<CreateDebugSceneOriginAppearance>>,
) {
    for entity in entities.iter() {
        if let Ok(mut entity_commands) = commands.get_entity(entity) {
            let mesh = meshes.add(Mesh::from(Cylinder {
                radius: 0.1,
                half_height: 1.0,
            }));
            let material = materials.add(StandardMaterial {
                base_color: Color::srgba(1.0, 0.0, 0.0, 1.0),
                unlit: true,
                ..Default::default()
            });
            entity_commands
                .insert((
                    Mesh3d(mesh),
                    MeshMaterial3d(material),
                    NotShadowCaster,
                    NotShadowReceiver,
                ))
                .remove::<CreateDebugSceneOriginAppearance>();
        }
    }
}

pub fn attach_mesh_and_material_to_fruit(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    fruits_without_appearance: Query<
        (
            Entity,
            Option<&SceneRoot>,
            Option<&Children>,
            Option<&FruitEaten>,
        ),
        (With<Fruit>, With<Transform>),
    >,
) {
    for (entity, scene_root, children, fruit_eaten) in fruits_without_appearance.iter() {
        //if its eaten, despawn all its children, if its not, give it scene root
        if fruit_eaten.is_some() {
            // despawn all children
            if let Some(children) = children {
                for child in children.iter() {
                    commands.entity(child).despawn();
                }
            }

            //remove scene root
            if scene_root.is_some() {
                commands.entity(entity).remove::<SceneRoot>();
            }
        } else {
            //if it doesnt have a scene root, give it one
            if scene_root.is_some() {
                continue;
            }
            // Give it a scene root
            let cell_scene =
                asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/cakeBirthday.glb"));

            commands
                .entity(entity)
                .insert(SceneRoot(cell_scene.clone()));
        }
    }
}

pub fn remove_mesh_from_disabled(
    mut commands: Commands,

    walls_without_appearance: Query<
        (Entity),
        (
            With<Disabled>,
            With<BlockAppearance>,
            Or<(With<Mesh3d>, With<MeshMaterial3d<StandardMaterial>>)>,
        ),
    >,
) {
    let mut rng = StdRng::seed_from_u64(123);

    for (entity) in walls_without_appearance.iter() {
        commands
            .entity(entity)
            .remove::<MeshMaterial3d<StandardMaterial>>()
            .remove::<Mesh3d>()
            .remove::<NotShadowCaster>()
            .remove::<NotShadowReceiver>()
            .remove::<GlobalTransform>()
            .remove::<bevy::camera::prelude::ViewVisibility>()
            .remove::<bevy::prelude::Visibility>();
    }
}
