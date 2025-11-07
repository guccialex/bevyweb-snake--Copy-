use super::*;

#[derive(Debug)]
pub struct ScaleRandomlyPatternedWallScene {
    pub height: i32,
    pub floor_width: i32,
    pub floor_length: i32,
}

impl Scene for ScaleRandomlyPatternedWallScene {
    fn get_endpoint(&self) -> Transform {
        Transform::from_translation(Vec3::new(
            0.0,
            self.height as f32,
            -self.floor_length as f32 - 1.0,
        ))
    }

    fn spawn_as_child(&self, world: &mut World, parent: Entity) {
        with_system_states!(
            world,
            using(Commands, ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
            |(mut commands, mut meshes, mut materials)| {
                commands.entity(parent).with_children(|parent| {
                    let mut rng = StdRng::seed_from_u64(123);

                    for x in -self.floor_width..=self.floor_width {
                        for y in 0..self.height {
                            let pos = Vec3::new(x as f32, y as f32, -self.floor_length as f32);

                            let mut ec = parent.spawn((Transform::from_translation(pos), Wall));
                            if rng.random_bool(0.5) {
                                ec.insert(Scalable);
                            }
                        }
                    }

                    // // --- Text Display ---
                    // parent.spawn((
                    //     DisplayTextWhenPlayerInRange(
                    //         "Time to leap of faith. Make sure you're fully extended.".to_string()
                    //     ),
                    //     RangeTargets::default(),
                    //     Transform::from_xyz(0.0, 0.0, 0.0),
                    // ));
                });
            }
        );

        // Spawn a box scene relative to transform
        let parent_transform = world.entity(parent).get::<Transform>().unwrap().clone();
        let target_transform =
            parent_transform * Transform::from_xyz(0.0, -1.0, -self.floor_length as f32);

        super::SpawnBoxScene::make_box_with_scalable(
            (-self.floor_width, 0, -self.floor_length),
            (self.floor_width, 0, self.floor_length),
            0.0,
        )
        .spawn_relative_to_transform(world, target_transform);
    }
}
