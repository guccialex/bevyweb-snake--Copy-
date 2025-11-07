

use super::*;

#[derive(Debug)]
pub struct SnakeScene;

impl Scene for SnakeScene {

    fn get_endpoint(&self) -> Transform {
        Transform::from_xyz(0.0, 0.0, 10.0)
    }

    fn spawn_as_child(&self, world: &mut World, parent: Entity) {
        // Deterministic RNG so tree decorations are stable between runs.
        let mut rng = StdRng::seed_from_u64(123);

        spawn_with_children!(
            world,
            parent,
            using(Commands, ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
            |(mut commands, mut meshes, mut materials), parent| {


                //determine what text to print

                //after finishing her dialogue, attach to the dialogue block, tell it, to close the dialogue block,
                //and tell it to make the sister move along this path


                // Create checkpoint entity with collider and triggers
                let mut x = parent.spawn((
                    tf!(4.0, 1.0, -4.0),
                    Collider::single_cube(Vec3::splat(3.0)),
                    Visibility::Visible,
                    DialogueComponent::from_dialogue_id(DialogueIdentifier::SnakeSisterIntro)
                ));

            }
        );





    }
}
