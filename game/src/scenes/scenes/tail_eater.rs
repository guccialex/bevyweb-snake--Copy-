use bevy::ecs::world;

use super::SpawnLineScene;
use super::*;


use std::{collections::HashSet, thread::current};



#[derive(Debug)]
pub struct TailEaterScene;

impl Scene for TailEaterScene {


    fn get_endpoint(&self) -> Transform {
        Transform::from_translation(Vec3::new(0.0, 0.0, -70.0))
    }


    fn spawn_as_child(&self, world: &mut World, parent: Entity) {
        // Deterministic RNG so tree decorations are stable between runs.
        let mut rng = StdRng::seed_from_u64(123);

        let square_size = 10;

        let parent_transform = world.entity(parent).get::<Transform>().unwrap().clone();
        let target_transform = parent_transform * tf!(0.0, -1.0, 0.0);

        



        spawn_with_children!(
            world,
            parent,
            using(Commands, ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
            |(mut commands, mut meshes, mut materials), parent| {

                // Create checkpoint entity with collider and triggers
                let mut x = parent.spawn((
                    tf!(4.0, 1.0, -4.0),
                    Collider::single_cube(Vec3::splat(3.0)),
                    Visibility::Visible,
                    DialogueComponent::from_dialogue_id(DialogueIdentifier::Instructions1)
                ));

                //if i didnt have dialogueblock how would it work? does dialogueblock function through trigger events?


                // let world_event = WorldEvent::Multiple(vec![
                //     WorldEvent::UpdateKeyRepeatRate( UpdateKeyRepeatRate {
                //         initial_delay: 0.1,
                //         repeat_rate: 0.01,
                //     }),
                //     WorldEvent::EditSnakeLength(EditSnakeLength(None, SnakeLengthUpdate::GrowBy(1))),
                //     WorldEvent::UpdateCheckpointMessage( UpdateCheckpointMessage(x.id())),
                // ]);

                // x.with_child(
                //     (
                //         world_event,
                //         TriggerMessageOnContactEvent::new(ContactEventType::Enter, ContactEventFilter::Player ),
                //     )  
                // );



            }
        );






        let mut cur = super::SpawnBoxScene::make_flat_ground(square_size, square_size).spawn_as_child_of_scene_origin_point(world, parent, target_transform);
        // let mut cur = super::SpawnBoxScene::make_flat_ground(square_size, square_size).spawn_as_child_of_scene_origin_point(world, parent, cur);
        // let mut cur = super::SpawnBoxScene::make_flat_ground(square_size, square_size).spawn_as_child_of_scene_origin_point(world, parent, cur);


    }
}

/*
what I want to use scene as, give start point, it makes itself with certain settings, it returns end point
they all have an end point, but you dont necessarily need to use it, if its not being used as a full scene, and jsut being used as a scene part
*/

fn spawn_start_thing(world: &mut World, mut cur: Transform) -> Transform {
    // {
    //     //make checkpoint
    //     let mut x = world.spawn((
    //         cur * tf!(0.0, 4.0, -8.0),
    //         RangeTargets::single_cube(Vec3::splat(5.0)),
    //     ));
    //     x.insert(SendMessagesOnContact::on_enter_send(
    //         UpdateCheckpointMessage(x.id()),
    //     ));
    // }

    // {
    //     //make update snake length checkpoint
    //     let mut x = world.spawn((
    //         cur * tf!(0.0, 4.0, -12.0),
    //         RangeTargets::single_cube(Vec3::splat(5.0)),
    //     ));
    //     x.insert(SendMessagesOnContact::on_enter_send(
    //         EditSnakeLength(None, SnakeLengthUpdate::GrowBy(1)),
    //     ));
    // }

    // {
    //     //make update snake length checkpoint
    //     let mut x = world.spawn((
    //         cur * tf!(0.0, 4.0, -16.0),
    //         RangeTargets::single_cube(Vec3::splat(5.0)),
    //     ));
    //     x.insert(SendMessagesOnContact::on_enter_send(
    //         UpdateKeyRepeatRate {
    //             initial_delay: 0.1,
    //             repeat_rate: 0.05,
    //         },
    //     ));
    // }

    world.spawn((cur * tf!(0.0, 1.0, -2.0), Fruit));

    cur = super::SpawnLineScene::new(15, Direction::ZMinus, 3)
        .spawn_relative_to_transform(world, cur);

    cur.translation.x += 3.0;

    cur = super::SpawnLineScene::new(15, Direction::ZMinus, 3)
        .spawn_relative_to_transform(world, cur);

    world.spawn((cur * tf!(0.0, 1.0, 1.0), Fruit));

    cur.translation.x += -3.0;
    cur.translation.z += -1.0;

    cur = super::SpawnLineScene::new(15, Direction::ZMinus, 3)
        .spawn_relative_to_transform(world, cur);

    //super::SpawnLineScene::new(3, Direction::YPlus, 1).spawn_relative_to_transform(world, cur * Transform::from_xyz(0.0, 1.0, 5.0) );

    cur = super::SpawnLineScene::new(15, Direction::XMinus, 3)
        .spawn_relative_to_transform(world, cur);

    cur = super::SpawnLineScene::new(15, Direction::XMinus, 3)
        .spawn_relative_to_transform(world, cur * tf!(0.0, -1.0, 0.0));

    // cur.rotate_y(std::f32::consts::FRAC_PI_2);

    cur = super::SpawnLineScene::new(15, Direction::ZMinus, 3)
        .spawn_relative_to_transform(world, cur * tf!(0.0, 0.0, 0.0));

    super::SpawnLineScene::new(1, Direction::YPlus, 3)
        .make_scalable()
        .spawn_relative_to_transform(world, cur * Transform::from_xyz(0.0, 1.0, 0.0));

    cur = super::SpawnLineScene::new(15, Direction::ZMinus, 3)
        .spawn_relative_to_transform(world, cur * tf!(0.0, 0.0, 0.0));

    // world.spawn((cur * tf!(0.0, 1.0, 1.0), Fruit));

    cur.translation.x += 2.0;

    cur = super::SpawnLineScene::new(15, Direction::ZMinus, 2)
        .spawn_relative_to_transform(world, cur * tf!(0.0, 0.0, 0.0));

    super::SpawnLineScene::new(2, Direction::YPlus, 2)
        .make_scalable()
        .spawn_relative_to_transform(world, cur * Transform::from_xyz(0.0, 1.0, 0.0));

    cur = super::SpawnLineScene::new(15, Direction::ZMinus, 2)
        .spawn_relative_to_transform(world, cur * tf!(0.0, 0.0, 0.0));

    world.spawn((cur * tf!(0.0, 1.0, 1.0), Fruit));

    cur.translation.x += -2.0;

    cur = super::SpawnLineScene::new(15, Direction::ZMinus, 1)
        .spawn_relative_to_transform(world, cur * tf!(0.0, 0.0, 0.0));

    super::SpawnLineScene::new(4, Direction::YPlus, 1)
        .make_scalable()
        .spawn_relative_to_transform(world, cur * Transform::from_xyz(0.0, 1.0, 0.0));

    cur = super::SpawnLineScene::new(15, Direction::ZMinus, 1)
        .spawn_relative_to_transform(world, cur * tf!(0.0, 0.0, 0.0));

    cur
}

fn spawn_loop_thing(world: &mut World, mut cur: Transform) -> Transform {
    let mut rng = StdRng::seed_from_u64(123);

    //make a loop
    if false {
        let len = 10;

        let mut cur = SpawnLineScene::new(15, Direction::ZPlus, 2)
            .spawn_relative_to_transform(world, cur * tf!(0.0, -1.0, 0.0));
        world.spawn((cur * tf!(0.0, 1.0, -1.0), Fruit));
        cur = SpawnLineScene::new(len - 1, Direction::XPlus, 2)
            .spawn_relative_to_transform(world, cur * tf!(1.0, -1.0, 0.0));
        cur = SpawnLineScene::new(len, Direction::ZPlus, 2)
            .spawn_relative_to_transform(world, cur * tf!(0.0, -1.0, 0.0));
        cur = SpawnLineScene::new(len * 2, Direction::XMinus, 2)
            .spawn_relative_to_transform(world, cur * tf!(0.0, -1.0, 0.0));
        cur = SpawnLineScene::new(len, Direction::ZMinus, 2)
            .spawn_relative_to_transform(world, cur * tf!(0.0, -1.0, 0.0));
        cur = SpawnLineScene::new(len, Direction::XPlus, 2)
            .spawn_relative_to_transform(world, cur * tf!(0.0, -1.0, 0.0));
        cur = SpawnLineScene::new(5, Direction::YPlus, 2)
            .make_scalable()
            .spawn_relative_to_transform(world, cur * tf!(0.0, 1.0, 0.0));
    };

    cur = super::SpawnLineScene::new(15, Direction::XMinus, 2)
        .spawn_relative_to_transform(world, cur * tf!(0.0, 0.0, 0.0));

    //make the same sort of loop but in the other direction
    // do this, make a loop that does in the ZMinus direction, instead of the zplus, but it should be the same otherwise
    if false {
        let len = 4;

        let mut cur = SpawnLineScene::new_thin(10, Direction::ZMinus)
            .spawn_relative_to_transform(world, cur * tf!(0.0, -1.0, 0.0));
        world.spawn((cur * tf!(0.0, 1.0, 1.0), Fruit));
        cur = SpawnLineScene::new_thin(len - 1, Direction::XPlus)
            .spawn_relative_to_transform(world, cur * tf!(1.0, -1.0, 0.0));
        cur = SpawnLineScene::new_thin(len, Direction::ZMinus)
            .spawn_relative_to_transform(world, cur * tf!(0.0, -1.0, 0.0));
        cur = SpawnLineScene::new_thin(len * 2, Direction::XMinus)
            .spawn_relative_to_transform(world, cur * tf!(0.0, -1.0, 0.0));
        cur = SpawnLineScene::new_thin(len, Direction::ZPlus)
            .spawn_relative_to_transform(world, cur * tf!(0.0, -1.0, 0.0));
        cur = SpawnLineScene::new_thin(len, Direction::XPlus)
            .spawn_relative_to_transform(world, cur * tf!(0.0, -1.0, 0.0));
        cur = SpawnLineScene::new_thin(5, Direction::YPlus)
            .make_scalable()
            .spawn_relative_to_transform(world, cur * tf!(0.0, 1.0, 0.0));
    };

    for x in 0..100 {
        let mut cur_direction = Direction::ZMinus;

        let random_lateral_direction = match rng.random_range(0..5) {
            0 => Direction::XPlus,
            1 => Direction::XMinus,
            2 => Direction::ZPlus,
            3 => Direction::YMinus,
            _ => Direction::ZMinus,
        };

        cur.translation += random_lateral_direction.to_vec3() * 2.0;

        let random_lateral_direction = match rng.random_range(0..6) {
            0 => Direction::XPlus,
            1 => Direction::XMinus,
            2 => Direction::ZPlus,
            _ => Direction::ZMinus,
        };
        cur = super::SpawnLineScene {
            length: rng.random_range(10..20),
            direction: random_lateral_direction,
            thickness: 2,
            scalable: true,
        }
        .spawn_relative_to_transform(world, cur);
    }

    cur
}
