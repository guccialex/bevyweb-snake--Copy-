use crate::*;
use bevy::prelude::*;

pub trait Scene: Send + Sync + std::fmt::Debug {
    fn get_name(&self) -> String {
        let full = std::any::type_name::<Self>();
        let short = full.rsplit("::").next().unwrap_or(full);
        short.to_string()
    }

    fn get_endpoint(&self) -> Transform {
        Transform::from_translation(Vec3::new(0.0, 0.0, -26.0))
    }

    //it's possible that instead of "get_endpoint", hte spawn_relative_to_transform, just, at the end of making everything,
    //spawns an object, which spawns a new scene which when you get in range, spawns a new scene

    fn spawn_as_child(&self, world: &mut World, parent: Entity);



    //what is the parent, how does this spawn relative to the parent, 


    //what parent is this relative to?
    //spawn the scene relative to this transform, and give it the parent, if this isnt being spawned as a new scene

    //the scene doesnt have an origin? why would it need to have one? Im not sure what teh arguments are

    fn spawn_relative_to_transform(&self, world: &mut World, transform: Transform) -> Transform {

        let scene_name = self.get_name();
        info!("Spawning scene: {}", scene_name);

        let scene_origin_point = world.spawn((
            transform,
            SceneOriginPoint {
                name: scene_name.clone(),
            },
        ))
        .id();

        let _ = world.write_message(LoadSerializedScene(transform, scene_name, scene_origin_point));


        self.spawn_as_child_of_scene_origin_point(world, scene_origin_point, Transform::IDENTITY)
    }



    //the scene origin point, and the transform relative to it
    fn spawn_as_child_of_scene_origin_point(&self, world: &mut World, scene_origin_point: Entity, additional_relative_transform: Transform) -> Transform {

        //get the scene_origin_point transform
        let transform = if let Some(scene_origin_transform) = world.entity(scene_origin_point).get::<Transform>() {
            *scene_origin_transform * additional_relative_transform
        } else {
            additional_relative_transform
        };

        //get the name of the scene_origin_point
        let scene_name = if let Some(scene_origin) = world.entity(scene_origin_point).get::<SceneOriginPoint>() {
            scene_origin.name.clone()
        } else {
            self.get_name()
        };


        self.spawn_as_child(world, scene_origin_point);

        world.flush();

        deparent_children(world, scene_origin_point, transform);        

        transform * self.get_endpoint()
    }

}


fn deparent_children(world: &mut World, entity_to_deparent: Entity, relative_transform: Transform) {

    let mut system_state: SystemState<(
        Commands,
        Query<(&Children), With<SceneOriginPoint>>,
        Query<&mut Transform, Without<SceneOriginPoint>>,
    )> = SystemState::new(world);

    let (mut commands, parent_query, mut children_transforms) = system_state.get_mut(world);

    if let Ok((children)) =
        parent_query.get(entity_to_deparent)
    {

        let children_vec: Vec<Entity> = children.iter().collect();

        for &child_entity in &children_vec {
            
            if let Ok(mut child_transform) = children_transforms.get_mut(child_entity) {
                //apply the parent transform then the relative transform to parent
                *child_transform = relative_transform * *child_transform;
            }

            commands
                .entity(child_entity)
                .insert(PartOfScene(entity_to_deparent));
        }

        commands
            .entity(entity_to_deparent)
            .remove_children(&children_vec);
    }

    system_state.apply(world);
    world.flush();
}
