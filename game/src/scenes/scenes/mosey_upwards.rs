use std::thread::current;

use super::*;

#[derive(Debug)]
pub struct MoseyUpwardsScene {
    pub height: i32,
    pub square_size: i32,
}

impl Scene for MoseyUpwardsScene {
    fn get_endpoint(&self) -> Transform {
        Transform::from_translation(Vec3::new(0.000, self.height as f32 + 1.0, -10.000))
    }

    fn spawn_as_child(&self, world: &mut World, parent: Entity) {
        //spawn the floor
        //spawn the wall on the side
        //spawn the

        let parent_transform = world.entity(parent).get::<Transform>().unwrap().clone();
        let target_transform =
            parent_transform * Transform::from_xyz(0.0, -1.0, -self.square_size as f32);

        super::SpawnBoxScene::make_box_with_scalable(
            (-self.square_size, 0, -self.square_size),
            (self.square_size, 0, self.square_size),
            0.3,
        )
        .spawn_relative_to_transform(world, target_transform);

        let target_transform = parent_transform
            * Transform::from_xyz(-self.square_size as f32, -1.0, -self.square_size as f32);
        super::SpawnBoxScene::make_box_with_scalable(
            (0, 0, -self.square_size),
            (0, self.height - 3, self.square_size),
            0.97,
        )
        .spawn_relative_to_transform(world, target_transform);

        super::SpawnBoxScene::make_box_with_scalable(
            (0, self.height - 2, -self.square_size),
            (0, self.height, self.square_size),
            0.5,
        )
        .spawn_relative_to_transform(world, target_transform);

        super::SpawnBoxScene::make_box_with_scalable(
            (0, self.height + 1, -self.square_size),
            (0, self.height + 4, self.square_size),
            0.05,
        )
        .spawn_relative_to_transform(world, target_transform);

        //spawn along the edge going up, on the forward side
        spawn_with_children!(world, parent, using(Commands), |(_commands,), parent| {
            let mut current_x_and_z = (-self.square_size + 1, -self.square_size * 2);

            for y in 0..(self.height as f32 * 0.6) as i32 {
                if current_x_and_z.1 >= self.square_size {
                    continue;
                }

                current_x_and_z.1 += 2;

                for z in 0..1 {
                    let position = Vec3::new(
                        current_x_and_z.0 as f32,
                        y as f32,
                        current_x_and_z.1 as f32 + z as f32,
                    );

                    parent.spawn((Transform::from_translation(position), Fruit));
                }
            }
        });

        //spawn along the edge behind
        spawn_with_children!(world, parent, using(Commands), |(_commands,), parent| {
            let mut current_x_and_z = (-self.square_size - 1, -self.square_size * 2);

            for y in -6..self.height {
                if current_x_and_z.1 >= 0 {
                    continue;
                }

                current_x_and_z.1 += 2;

                for z in 0..1 {
                    let position = Vec3::new(
                        current_x_and_z.0 as f32,
                        y as f32,
                        current_x_and_z.1 as f32 + z as f32,
                    );

                    parent.spawn((Transform::from_translation(position), Fruit));
                }
            }
        });

        spawn_with_children!(world, parent, using(Commands), |(_commands,), parent| {
            let mut rng = StdRng::seed_from_u64(123);

            let mut direction = Direction::XPlus;
            let mut current_position = Vec3::new(
                -(self.square_size / 2) as f32,
                0.0,
                -self.square_size as f32,
            );

            for y in 0..self.height {
                // current_x_and_z.0 += rng.random_range(-3..=3);
                // current_x_and_z.1 += rng.random_range(-3..=3);
                current_position = current_position + direction.to_vec3();

                if y % 5 == 0 {
                    direction.cycle_lateral();
                }

                for x in 0..1 {
                    for z in 0..1 {
                        let mut position = current_position;
                        position.x += x as f32;

                        if y < self.height / 2 || y % 2 == 0 {
                            parent.spawn((Transform::from_translation(position), Fruit));
                        }
                    }
                }

                current_position.y += 1.0;
            }
        });
    }
}
