use bevy::prelude::*;

use crate::*;

const DEMON_REACH_DISTANCE: f32 = 0.6;
const ADD_SPEED_AT_DISTANCE: f32 = 10.0;

#[derive(Component, Debug, Clone, Copy, Event)]
pub struct Demon {
    pub spawn_point: Vec3,
    pub speed: f32,
    pub reset_on_respawn: bool,
}

#[derive(Resource, Default, Debug)]
pub struct DemonManager {
    demons: Vec<Entity>,
    remove_all: bool,
}

impl DemonManager {
    pub fn remove_all_demons(&mut self) {
        self.remove_all = true;
    }
}

pub fn demon_plugin(app: &mut App) {
    app.init_resource::<DemonManager>()
        .add_observer(spawn_demon_on_event)
        .add_systems(
            Update,
            (
                cleanup_missing_demons,
                reset_demons_on_player_respawn,
                move_demons_towards_player,
            ),
        );
}

fn spawn_demon_on_event(
    trigger: On<Demon>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut manager: ResMut<DemonManager>,
) {
    let demon = *trigger;
    let spawn_point = demon.spawn_point;
    let gltf = asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/demon.glb"));
    let mut transform = Transform::from_translation(spawn_point);
    transform.scale = Vec3::splat(2.00);

    let demon_entity = commands.spawn((transform, demon, SceneRoot(gltf))).id();

    manager.demons.push(demon_entity);
}

fn cleanup_missing_demons(
    mut commands: Commands,
    mut manager: ResMut<DemonManager>,
    demons: Query<Entity, With<Demon>>,
) {
    if manager.remove_all {
        for entity in manager.demons.drain(..) {
            if let Ok(mut entity_commands) = commands.get_entity(entity) {
                entity_commands.despawn();
            }
        }
        manager.remove_all = false;
    }

    manager.demons.retain(|&entity| demons.get(entity).is_ok());
}

fn reset_demons_on_player_respawn(
    mut ev_respawn: MessageReader<RespawnMessage>,
    mut demons: Query<(&mut Transform, &Demon)>,
) {
    let mut events = ev_respawn.read();
    if events.next().is_none() {
        return;
    }

    for (mut transform, demon) in demons.iter_mut() {
        if demon.reset_on_respawn {
            transform.translation = demon.spawn_point;
        }
    }
}

fn move_demons_towards_player(
    time: Res<Time>,
    mut demons: Query<(&mut Transform, &Demon)>,
    player_query: Query<&Transform, (With<PlayerControlled>, Without<Demon>)>,
    mut ev_respawn: MessageWriter<RespawnMessage>,
) {
    let Some(player_transform) = player_query.iter().next() else {
        return;
    };

    let delta = time.delta_secs();

    for (mut transform, demon) in demons.iter_mut() {
        let mut to_player = player_transform.translation - transform.translation;
        let distance = to_player.length();
        let movement_speed = if distance > ADD_SPEED_AT_DISTANCE {
            demon.speed * distance / ADD_SPEED_AT_DISTANCE
        } else {
            demon.speed
        };

        if distance > f32::EPSILON {
            let direction = to_player / distance;
            let step = direction * movement_speed * delta;
            if step.length_squared() >= distance * distance {
                transform.translation = player_transform.translation;
            } else {
                transform.translation += step;
            }

            // Keep demons oriented toward the current target direction when moving.
            to_player = player_transform.translation - transform.translation;
            if to_player.length_squared() > f32::EPSILON {
                let forward = to_player.normalize();
                transform.look_to(forward, Vec3::Y);
            }
        }

        let current_distance = (player_transform.translation - transform.translation).length();

        if current_distance <= DEMON_REACH_DISTANCE {
            ev_respawn.write(RespawnMessage);
        }
    }
}
