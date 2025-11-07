use crate::scenes::Scene;
use crate::*;
use bevy::prelude::*;
use std::sync::Arc;

#[derive(Component)]
pub struct SpawnerOfScene {
    pub ticks_until_spawn: i32,
    //if repeat, when ticks_until_spawn is 0, set ticks_until_spawn to repeat value
    pub repeat: Option<i32>,
    pub scene: Arc<dyn Scene>,
    pub relative_transform: Transform,
}

pub fn spawner_of_scene_plugin(app: &mut App) {
    app.add_systems(
        Update,
        (spawn_scene_on_timer,).run_if(in_state(GameState::Playing)),
    );
}

fn spawn_scene_on_timer(world: &mut World) {
    let mut system_state: SystemState<(Commands, Query<(Entity, &mut SpawnerOfScene)>)> =
        SystemState::new(world);

    let (mut commands, mut scene_spawners) = system_state.get_mut(world);

    let mut scenes_to_spawn = Vec::new();

    for (entity, mut scene_spawner) in scene_spawners.iter_mut() {
        scene_spawner.ticks_until_spawn -= 1;

        if scene_spawner.ticks_until_spawn <= 0 {
            if let Some(repeat) = scene_spawner.repeat {
                scene_spawner.ticks_until_spawn = repeat;
            }

            scenes_to_spawn.push((
                scene_spawner.scene.clone(),
                scene_spawner.relative_transform,
            ));

            commands.entity(entity).despawn();
        }
    }

    for (scene, transform) in scenes_to_spawn {
        scene.spawn_relative_to_transform(world, transform);
    }

    system_state.apply(world);
}
