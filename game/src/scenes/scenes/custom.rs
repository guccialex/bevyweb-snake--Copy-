use super::*;

use std::{collections::HashSet, thread::current};

#[derive(Debug)]
pub struct MyCustomScene {
    pub number: usize,
}

impl Scene for MyCustomScene {
    fn get_endpoint(&self) -> Transform {
        match self.number {
            0 => Transform::from_xyz(0.0, 0.0, -38.0),
            _ => Transform::default(),
        }
    }

    fn get_name(&self) -> String {
        format!("CustomScene{}", self.number)
    }

    fn spawn_as_child(&self, world: &mut World, parent: Entity) {
        // Deterministic RNG so tree decorations are stable between runs.
        let mut rng = StdRng::seed_from_u64(123);

        let square_size = 2;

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
            |(mut commands, mut meshes, mut materials), parent| {}
        );
    }
}
