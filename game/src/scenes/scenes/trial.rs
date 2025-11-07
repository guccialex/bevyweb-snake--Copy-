use super::*;

use std::{collections::HashSet, thread::current};

/*

After beating trial 1, which the gauntlet master himself didn't make, it's a course by someone else, who's gone now

And after he says "hmm. you didn't sweat that very much, did you?"
"Maybe. I'll give you some choices. You do it again. It'll be harder."
"Would you rather, do it again with less time, fewer steps, or being chased around by a demon?"

Well. Like i said, you can respond to me by doing this challenge quick enough

so, let's say, 5 minutes, is, the timer, 3 minutes is the step minimum, and 1 minute you want the demon


After beating it while being chased by the demon


And then later, because it's obviously a trial in hte shape of a person, some snake can tell you "You know, you should try to collect the fruit in order"
"The cakes are fruit by the way, if that wasn't clear. It's confusing, but it would be more confusing for all of us to start calling them cakes."

Go, left hand, right hand, left foot, heart, kidney, liver, head

And then when you do that, something appears

maybe something that raises up high, and like, in this specific challenge you get an upgrade "descend slower" or something
so you can use that, and then like


"theres very few things I didn't plan or forsee" the snake gauntlet master says





"
There are only like 3 rules regarding your movement

You move by pressing in the direction you want to move

If your head is directly next to something which is colored, including a colored segment of your own body, you can move into it, in which case you will move upwards

If your body is unsupported after three steps it will fall down on your next move if your next move is not into a scalable wall, or onto another object



"

*/



macro_rules! tf {
    ($x:expr, $y:expr, $z:expr) => {
        Transform::from_xyz($x as f32, $y as f32, $z as f32)
    };
}


#[derive(Debug)]
pub struct TrialScene {
    pub number: usize,
}

impl Scene for TrialScene {
    fn get_endpoint(&self) -> Transform {
        match self.number {
            0 => Transform::from_xyz(0.0, 0.0, -38.0),
            1 => Transform::from_xyz(0.0, 0.0, -55.0),
            _ => Transform::default(),
        }
    }

    fn get_name(&self) -> String {
        format!("TrialScene{}", self.number)
    }

    fn spawn_as_child(&self, world: &mut World, parent: Entity) {
        // Deterministic RNG so tree decorations are stable between runs.
        let mut rng = StdRng::seed_from_u64(123);

        let square_size = 10;

        let parent_transform = world.entity(parent).get::<Transform>().unwrap().clone();
        let target_transform =
            parent_transform * Transform::from_xyz(0.0, -1.0, -square_size as f32);

        super::SpawnBoxScene::make_box_with_scalable(
            (-square_size, 0, -square_size),
            (square_size, 0, square_size),
            0.0,
        )
        .spawn_relative_to_transform(world, target_transform);





        spawn_with_children!(
            world,
            parent,
            using(Commands, ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
            |(mut commands, mut meshes, mut materials), parent| {


                if self.number == 0 {
                    let mut collider_entity = parent.spawn((
                        tf!(1.0, 1.0, 6.0),
                        Collider::single_cube(Vec3::splat(1.0)),
                        Visibility::Visible,
                    ));
                    
                    let collider_id = collider_entity.id();
                    
                    collider_entity.with_children(|parent| {
                        // Trigger for SetTo(1) snake length on enter
                        parent.spawn((
                            WorldEvent::EditSnakeLength(EditSnakeLength(None, SnakeLengthUpdate::SetTo(1))),
                            TriggerMessageOnContactEvent::new(
                                ContactEventType::Enter,
                                ContactEventFilter::Player,
                            ),
                        ));

                        // Trigger for UpdateCheckpointMessage on enter
                        parent.spawn((
                            WorldEvent::UpdateCheckpointMessage(UpdateCheckpointMessage(collider_id)),
                            TriggerMessageOnContactEvent::new(
                                ContactEventType::Enter,
                                ContactEventFilter::Player,
                            ),
                        ));
                        
                        // Trigger for RespawnFruit on enter
                        parent.spawn((
                            WorldEvent::RespawnFruit(RespawnFruit),
                            TriggerMessageOnContactEvent::new(
                                ContactEventType::Enter,
                                ContactEventFilter::Player,
                            ),
                        ));
                    });
                }

            }
        );
    }
}
