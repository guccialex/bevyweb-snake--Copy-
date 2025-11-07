use super::super::Scene; // Import the Scene trait
use crate::*;
use bevy::prelude::*;
use rand::prelude::*;
use rand::rngs::StdRng;

// --- Scene Struct ---
#[derive(Debug)]
pub struct ClimbTubeScene {
    pub height: i32,
    pub square_size: i32,
}

// --- Scene Implementation ---
impl Scene for ClimbTubeScene {
    fn spawn_as_child(&self, world: &mut World, parent: Entity) {
        let parent_transform = world.entity(parent).get::<Transform>().unwrap().clone();
        let target_transform =
            parent_transform * Transform::from_xyz(0.0, -1.0, -self.square_size as f32);

        super::SpawnBoxScene::make_box_with_scalable(
            (-self.square_size, 0, -self.square_size),
            (self.square_size, 0, self.square_size),
            0.0,
        )
        .spawn_relative_to_transform(world, target_transform);

        // four walls (programmatically generated)
        //
        // We generate the four walls by iterating over the two axes (x, z)
        // and the two signs (-1, 1). For walls aligned with X, x is fixed at ±square_size
        // and spans Z from -square_size..=square_size. For walls aligned with Z, z is fixed
        // at ±square_size and spans X from -square_size..=square_size.
        //
        // This removes duplication while keeping the exact original geometry.
        for &(axis_is_x, sign) in &[(true, -1), (true, 1), (false, 1), (false, -1)] {
            let (min, max) = if axis_is_x {
                let x = sign * self.square_size;
                (
                    (x, 1, -self.square_size),
                    (x, self.height, self.square_size),
                )
            } else {
                let z = sign * self.square_size;
                (
                    (-self.square_size, 1, z),
                    (self.square_size, self.height, z),
                )
            };

            super::SpawnBoxScene::make_box_with_scalable(min, max, 1.0)
                .spawn_relative_to_transform(world, target_transform);
        }

        //When this is commented out, it works
        //but when its not I get an error
        spawn_with_children!(world, parent, using(Commands), |(_commands,), parent| {
            //make two cubes with the "DeleteEntitiesOverlappingWith" component
            //spawn along the edge going up, on the forward side

            let position = Vec3::new(0.0, 0.0, 0.0);
            parent.spawn((
                Transform::from_translation(position),
                DeleteEntitiesOverlappingWith,
                //Wall,
            ));

            let position = Vec3::new(0.0, 1.0, 0.0);
            parent.spawn((
                Transform::from_translation(position),
                DeleteEntitiesOverlappingWith,
                //Wall,
            ));
        });

        //     parent.spawn((
        //         DisplayTextWhenPlayerInRange("Welcome to the gauntlet. Take your time, but maybe not too long. There are plenty of other snakes who would be happy to take your place.".to_string()),
        //         RangeTarget::new(Vec3::new(1.0, 1.0, 1.0)),
        //         Transform::from_xyz(3.0, 0.0, 0.0),
        //     ));
    }
}
