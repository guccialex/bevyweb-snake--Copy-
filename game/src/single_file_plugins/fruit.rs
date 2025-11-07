use crate::*;
use bevy::ecs::entity_disabling::Disabled;
use bevy::prelude::*;

#[derive(Component, Default, Reflect)]
#[require(PartOfEnvironment)]
#[reflect(Component)]
pub struct Fruit;

#[derive(Component, Default)]
pub struct FruitEaten;

#[derive(Component, Default)]
pub struct FruitSpawner(pub Vec<Vec3>);

#[derive(Resource)]
struct SpawnFruitTimer(Timer);

#[derive(Message, Debug)]
pub struct SnakeEatingFruitEvent {
    pub snake: Entity,
    pub fruit: Entity,
}

#[derive(Message, Clone, Default)]
pub struct RespawnFruit;

pub fn fruit_plugin(app: &mut App) {
    app.add_message::<SnakeEatingFruitEvent>()
        .add_message::<RespawnFruit>()
        .insert_resource(SpawnFruitTimer(Timer::from_seconds(
            0.1,
            TimerMode::Repeating,
        )))
        .add_systems(
            Update,
            (
                spawn_fruit_from_spawner,
                tick_fruit_spawn_timer,
                eat_fruit,
                respawn_fruit_on_event,
            ),
        );
}

//check if the fruit is within 0.5 distance of the
// if fruit is eaten, send an event to create a new follower
fn eat_fruit(
    mut query: ParamSet<(
        Query<(Entity, &Transform, &SnakePart)>, //Without<Following>
        Query<(Entity, &Transform), (With<Fruit>, Without<FruitEaten>)>,
    )>,

    mut eventwriter: MessageWriter<SnakeEatingFruitEvent>,

    mut commands: Commands,
) {
    let fruitsandtransform = query
        .p1()
        .into_iter()
        .map(|(x, y)| (x.clone(), y.clone()))
        .collect::<Vec<_>>();

    //check overlap between fruit and snake
    for (first_in_following_chain_entity, first_in_following_chain_transform, snakepart) in
        query.p0()
    {
        for (fruitentity, fruittransform) in fruitsandtransform.clone() {
            if NarrowCell::are_transforms_in_the_same_cell(
                first_in_following_chain_transform,
                &fruittransform,
            ) {
                eventwriter.write(SnakeEatingFruitEvent {
                    snake: snakepart.0,
                    fruit: fruitentity,
                });

                commands.entity(fruitentity).insert(FruitEaten);
            }
        }
    }
}

fn respawn_fruit_on_event(
    mut ev: MessageReader<RespawnFruit>,
    enabled_fruits: Query<Entity, (With<Fruit>, With<FruitEaten>, Without<Disabled>)>,
    disabled_fruits: Query<Entity, (With<Fruit>, With<FruitEaten>, With<Disabled>)>,
    mut commands: Commands,
) {
    // If no events, early out to avoid borrowing queries unnecessarily.
    if ev.is_empty() {
        return;
    }

    for _ in ev.read() {
        for e in enabled_fruits.iter() {
            commands.entity(e).remove::<FruitEaten>();
        }
        for e in disabled_fruits.iter() {
            commands.entity(e).remove::<FruitEaten>();
        }
    }
}

// control the game character
fn tick_fruit_spawn_timer(mut timer: ResMut<SpawnFruitTimer>, time: Res<Time>) {
    timer.0.tick(time.delta());
}

//TODO, this should spawn a new fruit if none of this fruits spawned exists, right now it just spawns when there are none in the entire map
fn spawn_fruit_from_spawner(
    mut commands: Commands,
    mut fruit_spawners: Query<(Entity, &mut FruitSpawner, &Transform)>,
    fruits: Query<&Fruit>,
    asset_server: Res<AssetServer>,
) {
    for (spawner_entity, mut spawner, spawner_transform) in fruit_spawners.iter_mut() {
        if !spawner.0.is_empty() {
            let fruit_pos = spawner.0.remove(0);
            let fruit_transform = Transform::from_translation(fruit_pos);
            let fruit_transform = *spawner_transform * fruit_transform;

            commands.spawn((fruit_transform, Fruit));
        }

        if spawner.0.is_empty() {
            commands.entity(spawner_entity).despawn();
        }
    }
}
