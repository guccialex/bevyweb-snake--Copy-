use std::thread::current;

use super::*;

#[derive(Debug)]
pub struct StepLimitChallengesScene;

impl Scene for StepLimitChallengesScene {
    fn get_endpoint(&self) -> Transform {
        Transform::from_translation(Vec3::new(0.000, 0.0, -20.000))
    }

    fn spawn_as_child(&self, world: &mut World, parent: Entity) {
        //spawn the floor
        //spawn the wall on the side
        //spawn the

        // fn entering_range_target(&self) -> RangeTargets {
        //     RangeTargets::new_empty().add_range(Transform::default(), Vec3::new(5.0, 5.0, 1.0))
        // }

        // fn entering_set_snake_length(&self) -> Option<u32> {
        //     Some(8)
        // }

        let width = 40;
        let length = 5;

        let parent_transform = world.entity(parent).get::<Transform>().unwrap().clone();
        let target_transform = parent_transform * Transform::from_xyz(0.0, -1.0, -length as f32);

        super::SpawnBoxScene::make_box_with_scalable((0, 0, -length), (width, 0, length), 0.3)
            .spawn_relative_to_transform(world, target_transform);

        spawn_with_children!(world, parent, using(Commands), |(_commands,), parent| {
            let transform = Transform::from_translation(Vec3::new(4.000, 0.000, -10.000));

            parent.spawn((transform, StepsUntilDespawn::new(24)));

            let transform = Transform::from_translation(Vec3::new(18.000, 0.000, -10.000));
            parent.spawn((transform, StepsUntilDespawn::new(58)));
        });
    }
}
