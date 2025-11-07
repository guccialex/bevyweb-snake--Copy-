use bevy::prelude::*;
use bevy::scene::ron;
use bevy::scene::serde::SceneDeserializer;
use bevy::scene::{DynamicScene, InstanceId, SceneSpawner};
use serde::de::DeserializeSeed;
use std::collections::HashMap;

use crate::scenes::scene_saving_and_loading::SerializedSceneContents;
use crate::*;

#[derive(Message, Clone)]
pub struct LoadSerializedScene(pub Transform, pub String, pub Entity);

#[derive(Resource, Default)]
struct QueuedScenes {
    pending_requests: Vec<LoadSerializedScene>,
    ready_to_load: Vec<(Transform, String, Entity)>,
}

impl QueuedScenes {
    fn process_pending(&mut self, scene_contents: &SerializedSceneContents) {
        self.pending_requests.retain(|request| {
            if let Some(ron_str) = scene_contents.scenes.get(&request.1) {
                self.ready_to_load.push((request.0, ron_str.clone(), request.2));
                false
            } else {
                true
            }
        });
    }
}

#[derive(Resource, Default)]
struct SceneInstanceTracking {
    instance_to_origin: HashMap<InstanceId, Entity>,
}

pub fn scene_loading_plugin(app: &mut App) {
    app.init_resource::<QueuedScenes>()
        .init_resource::<SceneInstanceTracking>()
        .add_message::<LoadSerializedScene>()
        .add_systems(Update, (load_scenes, assign_part_of_scene).chain());
}

fn load_scenes(
    mut queued: ResMut<QueuedScenes>,
    scene_contents: Res<SerializedSceneContents>,
    mut events: MessageReader<LoadSerializedScene>,
    mut scenes: ResMut<Assets<DynamicScene>>,
    mut spawner: ResMut<SceneSpawner>,
    mut tracking: ResMut<SceneInstanceTracking>,
    registry: Res<AppTypeRegistry>,
) {
    for event in events.read() {
        queued.pending_requests.push(event.clone());
    }

    queued.process_pending(&scene_contents);

    for (parent_transform, ron_str, origin_entity) in queued.ready_to_load.drain(..) {
        let instance = spawn_scene_from_ron(parent_transform, &ron_str, &mut scenes, &mut spawner, &registry);
        if let Some(instance) = instance {
            tracking.instance_to_origin.insert(instance, origin_entity);
        }
    }
}

fn spawn_scene_from_ron(
    parent_transform: Transform,
    ron_str: &str,
    scenes: &mut Assets<DynamicScene>,
    spawner: &mut SceneSpawner,
    registry: &AppTypeRegistry,
) -> Option<InstanceId> {
    info!("Loading scene of {} chars", ron_str.len());

    let mut ron_de = match ron::Deserializer::from_str(ron_str) {
        Ok(de) => de,
        Err(err) => {
            error!("Failed to create RON deserializer: {:?}", err);
            return None;
        }
    };

    let registry_read = registry.read();
    let deserializer = SceneDeserializer {
        type_registry: &registry_read,
    };

    let mut dynamic_scene = match deserializer.deserialize(&mut ron_de) {
        Ok(scene) => scene,
        Err(err) => {
            error!("Failed to deserialize scene: {:?}", err);
            return None;
        }
    };

    transform_to_world_space(&mut dynamic_scene, &parent_transform);

    let handle = scenes.add(dynamic_scene);
    Some(spawner.spawn_dynamic(handle))
}

fn assign_part_of_scene(
    mut commands: Commands,
    mut tracking: ResMut<SceneInstanceTracking>,
    spawner: Res<SceneSpawner>,
    query: Query<Entity, (Without<PartOfScene>, Without<SceneOriginPoint>)>,
) {
    tracking.instance_to_origin.retain(|instance_id, origin_entity| {
        let entities: Vec<Entity> = spawner.iter_instance_entities(*instance_id).collect();
        
        if entities.is_empty() {
            return true;
        }
        
        for entity in entities {
            if query.contains(entity) {
                commands.entity(entity).insert(PartOfScene(*origin_entity));
            }
        }
        false
    });
}

fn transform_to_world_space(dynamic_scene: &mut DynamicScene, parent_transform: &Transform) {
    for entity in &mut dynamic_scene.entities {
        for component in &mut entity.components {
            if let Some(transform) = component.try_downcast_mut::<Transform>() {
                *transform = *parent_transform * *transform;
            }
        }
    }
}
