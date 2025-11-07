use super::*;

#[derive(Debug)]
pub struct StartScene;

impl Scene for StartScene {

    fn spawn_as_child(&self, world: &mut World, parent: Entity) {
        with_system_states!(
            world,
            using(Commands, ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
            |(mut commands, mut meshes, mut materials)| {
                commands.entity(parent).with_children(|parent| {
    
                    for x in -12..=12 as i32 {
                        for z in -24..=0 as i32 {
                            let position = Vec3::new(x as f32, -1.0, z as f32);

                            parent.spawn((Transform::from_translation(position), Wall));
                        }
                    }

                    
                });
            }
        );
    }
}
