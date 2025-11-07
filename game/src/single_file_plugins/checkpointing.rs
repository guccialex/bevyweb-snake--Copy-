use crate::*;
use bevy::prelude::*;

const FALL_RESET_Y: f32 = -300.0;
const HIDDEN_SEGMENT_POSITION: Vec3 = Vec3::new(0.0, -500.0, 0.0);

/*
Any entity can be a checkpoint? just as long as it has a transform. the UpdateCheckpointMessage event tells what to make the current checkpoint
What does the "checkpoint" struct do? it has a name associated... Why does it need a name?


How does saving and loading work?

Everything labeled with



One entity with its transform is the scene origin for each scene,SceneOrigin(String name)
and then all of the children have a reference to it, called "Child of Scene( Entity )" and also "SaveThisEntity" that informs that entity should be saved

and it has nothing to do with checkpoints

I get from the files the mappings of: SceneName to the entites that spawn relative to it's origin


*/

#[derive(Resource, Debug)]
pub struct CurrentCheckpoint(pub Entity);

#[derive(Message, Debug, Clone)]
pub struct RespawnMessage;

#[derive(Event, Debug, Clone)]
pub struct UpdateCheckpointMessage(pub Entity);

#[derive(Component, Debug)]
struct CheckpointCandle;

/// Registers systems and resources for checkpointing:
/// - initializes a default checkpoint
/// - updates the current checkpoint in response to events
/// - resets the player to the checkpoint if they fall below a threshold
pub fn checkpointing_plugin(app: &mut App) {
    app.add_message::<RespawnMessage>()
        .add_observer(update_checkpoint_on_event)
        .add_systems(OnEnter(GameState::Playing), setup_default_checkpoint)
        // Core checkpoint update + respawn systems (only while playing)
        .add_systems(
            Update,
            (
                reset_player_if_fallen,   // only sends the event
                send_respawn_on_press,    // manual respawn key
                perform_respawn_on_event, // handles the actual respawn
            )
                .run_if(in_state(GameState::Playing)),
        )
        // Visual candle sync runs when the checkpoint changes (and only while playing)
        .add_systems(
            Update,
            sync_checkpoint_candle
                .run_if(in_state(GameState::Playing))
                .run_if(resource_changed::<CurrentCheckpoint>),
        );
}

fn setup_default_checkpoint(mut commands: Commands) {
    let default_spawn = commands
        .spawn((
            Transform::from_translation(Vec3::ZERO),
            GlobalTransform::default(),
        ))
        .id();

    commands.insert_resource(CurrentCheckpoint(default_spawn));
}

fn update_checkpoint_on_event(
    update: On<UpdateCheckpointMessage>,
    mut current_checkpoint: ResMut<CurrentCheckpoint>,
    game_state: Res<State<GameState>>,
) {
    let target = update.0;

    if current_checkpoint.0 == target {
        return;
    }

    current_checkpoint.0 = target;
}

fn reset_player_if_fallen(
    mut ev_respawn: MessageWriter<RespawnMessage>,
    player_query: Query<&Transform, With<PlayerControlled>>,
) {
    let Ok(transform) = player_query.single() else {
        return;
    };

    if transform.translation.y < FALL_RESET_Y {
        ev_respawn.write(RespawnMessage);
    }
}

fn send_respawn_on_press(
    input: Res<GameInputState>,
    mut ev_respawn: MessageWriter<RespawnMessage>,
) {
    if input.is_just_pressed(GameAction::Respawn) {
        ev_respawn.write(RespawnMessage);
    }
}

fn perform_respawn_on_event(
    mut ev_respawn: MessageReader<RespawnMessage>,
    // Player-controlled snake head (entity, owning snake, transform)
    mut player_query: Query<(Entity, &SnakePart, &mut Transform), With<PlayerControlled>>,
    current_checkpoint: Res<CurrentCheckpoint>,
    // Used to read the checkpoint's transform (exclude any snake parts to avoid borrow overlap)
    checkpoint_transforms: Query<&Transform, (Without<PlayerControlled>, Without<SnakePart>)>,
    // Access to the snake aggregate to get the chain of parts
    snakes: Query<&Snake>,
    // Mutably update transforms for snake parts
    mut part_transforms: Query<&mut Transform, (With<SnakePart>, Without<PlayerControlled>)>,
) {
    let mut events = ev_respawn.read();
    if events.next().is_none() {
        return;
    }

    let Ok((head_entity, head_part, mut head_transform)) = player_query.single_mut() else {
        return;
    };

    let Ok(target_transform) = checkpoint_transforms.get(current_checkpoint.0) else {
        warn!("Current checkpoint entity missing Transform; cannot reset player");
        return;
    };

    // Teleport the head to the current checkpoint position
    head_transform.translation = target_transform.translation + Vec3::Y;

    // Move all non-head segments of this snake far below the world
    if let Ok(snake) = snakes.get(head_part.0) {
        for &segment in snake.snake_chain.iter().skip(1) {
            if segment == head_entity {
                continue;
            }
            if let Ok(mut transform) = part_transforms.get_mut(segment) {
                transform.translation = HIDDEN_SEGMENT_POSITION;
            }
        }
    }
}

/// Keeps the shared checkpoint candle aligned with the active checkpoint.
fn sync_checkpoint_candle(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    current: Res<CurrentCheckpoint>,
    mut candle_query: Query<(Entity, &mut Transform), With<CheckpointCandle>>,
    checkpoint_transforms: Query<&GlobalTransform, Without<CheckpointCandle>>,
) {
    let Ok(target_transform) = checkpoint_transforms.get(current.0) else {
        return;
    };

    let target_translation = target_transform.translation();

    if let Some((_entity, mut transform)) = candle_query.iter_mut().next() {
        transform.translation = target_translation;
    } else {
        spawn_checkpoint_candle(&mut commands, &asset_server, target_translation);
    }
}

fn spawn_checkpoint_candle(commands: &mut Commands, asset_server: &AssetServer, translation: Vec3) {
    commands
        .spawn((
            Transform::from_translation(translation),
            Visibility::Visible,
            CheckpointCandle,
        ))
        .with_children(|builder| {
            let gltf = asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/candle.glb"));
            builder.spawn((SceneRoot(gltf), Transform::from_xyz(0.0, -0.35, 0.0)));

            builder.spawn((
                PointLight {
                    color: Color::Srgba(Srgba::new(1.0, 0.8, 0.6, 1.0)),
                    intensity: 20000.0,
                    range: 15.0,
                    shadows_enabled: false,
                    ..default()
                },
                Transform::from_xyz(0.0, 0.7, 0.0),
            ));
        });
}
