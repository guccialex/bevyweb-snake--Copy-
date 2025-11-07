use bevy::prelude::*;
use bevy::scene::DynamicSceneBuilder;
use std::collections::HashMap;

use crate::*;

#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct SaveEntity;

#[derive(Message, Clone)]
pub struct SaveSerializedScene;

pub fn scene_saving_plugin(app: &mut App) {
    app.add_message::<SaveSerializedScene>()
        .add_systems(Startup, register_app_types)
        .add_systems(Update, save_scenes_on_request);
}

fn register_app_types(type_registry: ResMut<AppTypeRegistry>) {
    let mut registry = type_registry.write();
    registry.register::<Wall>();
    registry.register::<Physical>();
    registry.register::<SaveEntity>();
    registry.register::<Scalable>();
    registry.register::<Fruit>();
    registry.register::<DeleteEntitiesOverlappingWith>();
}

fn save_scenes_on_request(world: &mut World) {
    let mut system_state = SystemState::<MessageReader<SaveSerializedScene>>::new(world);
    let mut reader = system_state.get_mut(world);
    
    let should_save = reader.read().next().is_some();
    system_state.apply(world);

    if !should_save {
        return;
    }

    let entities_by_scene = collect_entities_by_scene(world);
    let scene_info = collect_scene_info(world);

    for (part_of_scene, entities) in entities_by_scene {
        if let Some((scene_name, scene_transform)) = scene_info.get(&part_of_scene.0) {
            save_scene(world, entities, scene_name, scene_transform);
        } else {
            error!(
                "Could not find scene info for PartOfScene entity: {:?}",
                part_of_scene.0
            );
        }
    }
}

fn collect_entities_by_scene(world: &mut World) -> HashMap<PartOfScene, Vec<Entity>> {
    use bevy::ecs::entity_disabling::Disabled;

    let mut active_entities: Vec<(PartOfScene, Entity)> = world
        .query_filtered::<(Entity, &PartOfScene), With<SaveEntity>>()
        .iter(world)
        .map(|(entity, part)| (part.clone(), entity))
        .collect();

    let disabled_entities: Vec<(PartOfScene, Entity)> = world
        .query_filtered::<(Entity, &PartOfScene), (With<SaveEntity>, With<Disabled>)>()
        .iter(world)
        .map(|(entity, part)| (part.clone(), entity))
        .collect();

    active_entities.extend(disabled_entities);

    active_entities
        .into_iter()
        .fold(HashMap::new(), |mut acc, (part, entity)| {
            acc.entry(part).or_insert_with(Vec::new).push(entity);
            acc
        })
}

fn collect_scene_info(world: &mut World) -> HashMap<Entity, (String, Transform)> {
    world
        .query_filtered::<(Entity, &SceneOriginPoint, &Transform), ()>()
        .iter(world)
        .map(|(entity, origin, transform)| (entity, (origin.name.clone(), *transform)))
        .collect()
}

fn save_scene(
    world: &mut World,
    entities: Vec<Entity>,
    scene_name: &str,
    scene_transform: &Transform,
) {
    info!("Saving scene: {}", scene_name);

    let mut dynamic_scene = DynamicSceneBuilder::from_world(world)
        .allow_all()
        .deny_all_resources()
        .deny_all_components()
        .allow_component::<Transform>()
        .allow_component::<Wall>()
        .allow_component::<Physical>()
        .allow_component::<Scalable>()
        .allow_component::<Fruit>()
        .allow_component::<SaveEntity>()
        .allow_component::<DeleteEntitiesOverlappingWith>()
        .extract_entities(entities.iter().cloned())
        .remove_empty_entities()
        .build();

    transform_to_local_space(&mut dynamic_scene, scene_transform);

    let type_registry = world.resource::<AppTypeRegistry>();
    let serialized = match dynamic_scene.serialize(&type_registry.read()) {
        Ok(data) => data,
        Err(e) => {
            error!("Scene serialization failed for '{}': {:?}", scene_name, e);
            return;
        }
    };

    info!("Serialized scene '{}': {} chars", scene_name, serialized.len());

    let scene_name = scene_name.to_string();
    let task_pool = bevy::tasks::IoTaskPool::get();
    task_pool.spawn(async move {
        utils::requests::send_scene_message_to_server(scene_name, serialized).await;
    });
}

fn transform_to_local_space(
    dynamic_scene: &mut bevy::scene::DynamicScene,
    parent_transform: &Transform,
) {
    let parent_matrix = parent_transform.to_matrix();

    for entity in &mut dynamic_scene.entities {
        for component in &mut entity.components {
            if let Some(transform) = component.try_downcast_mut::<Transform>() {
                let world_matrix = transform.to_matrix();
                let local_matrix = parent_matrix.inverse() * world_matrix;
                *transform = Transform::from_matrix(local_matrix);
            }
        }
    }
}
