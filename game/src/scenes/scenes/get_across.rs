use super::*;

#[derive(Debug)]
pub struct GetAcrossScene {
    pub gap_size: i32,
    pub square_size: i32,
    pub height: i32,
    pub set_snake_length_on_contact: Option<u32>,
}

impl Default for GetAcrossScene {
    fn default() -> Self {
        Self {
            gap_size: 0,
            square_size: 3,
            height: 0,
            set_snake_length_on_contact: Some(3),
        }
    }
}

impl GetAcrossScene {
    pub fn default_challenge() -> Vec<Self> {
        // tuple order: (gap_size, square_size, set_snake_length_on_contact)
        let params: Vec<(i32, i32, Option<u32>)> = vec![
            (2, 3, Some(3)),
            (3, 3, Some(4)),
            (4, 3, Some(7)),
            (5, 3, Some(8)),
            (6, 3, Some(9)),
            //you can do 7 with 10, but it is very hard, 11 is moderate
            //you have to make a spiral sticking off the edge so you can
            //get it to extend 1 over to keep yourself supported for 4 on the first part before drop
            //and climb over one of the things that you made
            (7, 3, Some(10)),
            //8 is also kinda hard, but you can do it with 11
            (8, 3, Some(11)),
            //9 you can do with 12
            (9, 3, Some(12)),
            //10 you can do with 13
            (10, 3, Some(13)),
            //there are harder ways to do 11, like if there were different requirements other than do this with this length
            //but with just length limits, with 15 you  can do it simply, just doing the same strat
            (11, 3, Some(15)),
            //i dont know if you can do 12 with 15, but you can do it with 16, and with 16 its easier than doing 11 with 15
            (12, 3, Some(16)),
            //you can do 13 with 17, and its hard, same start as 11
            //this is the 5 start difficulty one because it requires you like, sticking out and going over to the edge of your tail part to make the distance
            (13, 3, Some(17)),
            //this probably requires 19, seems like same strat from before, but 15 should require a different strat
            (14, 3, Some(19)),
            //the fact that this seems like it can be done with maybe one or two less than 21 makes me question if i can do 14 with 18, but probably not
            (15, 3, Some(21)),
        ];

        params
            .into_iter()
            .map(
                |(gap_size, square_size, set_snake_length_on_contact)| Self {
                    gap_size,
                    square_size,
                    set_snake_length_on_contact,
                    ..Default::default() // sets height = 0 and other defaults
                },
            )
            .collect()
    }

    pub fn default_height_challenge() -> Vec<Self> {
        // tuple order: (height, set_snake_length_on_contact)
        let params: Vec<(i32, Option<u32>)> =
            vec![(2, Some(8)), (3, Some(12)), (3, Some(12)), (4, Some(16))];

        params
            .into_iter()
            .map(|(height, set_snake_length_on_contact)| Self {
                square_size: 5,
                height,
                set_snake_length_on_contact,
                ..Default::default() // sets height = 0 and other defaults
            })
            .collect()
    }
}

impl Scene for GetAcrossScene {
    fn get_endpoint(&self) -> Transform {
        Transform::from_translation(Vec3::new(
            0.0,
            self.height as f32,
            -(self.gap_size + self.square_size) as f32,
        ))
    }

    fn spawn_as_child(&self, world: &mut World, parent: Entity) {
        with_system_states!(
            world,
            using(Commands, ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
            |(mut commands, mut meshes, mut materials)| {
                commands.entity(parent).with_children(|parent| {
                    let offset = Vec3 {
                        x: -(self.square_size / 2) as f32,
                        y: -1.0, // self.height as f32  - 1.0,
                        z: -(self.gap_size) as f32,
                    };

                    for x in 0..self.square_size as i32 {
                        for z in 0..self.square_size as i32 {
                            let position = Vec3::new(x as f32, 0.0, z as f32) + offset;

                            parent.spawn((Transform::from_translation(position), Wall));
                        }
                    }
                });
            }
        );
    }
}
