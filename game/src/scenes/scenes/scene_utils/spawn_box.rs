use super::*;
use crate::Direction;
use std::collections::HashSet;

#[derive(Debug, Clone)]
pub struct SpawnBoxScene {
    pub min: (i32, i32, i32),
    pub max: (i32, i32, i32),

    /// Probability that a spawned wall block is marked scalable (1.0 = always, 0.0 = never).
    pub scalable_percentage: f64,
    pub x_plus: bool,
    pub x_min: bool,
    pub y_plus: bool,
    pub y_min: bool,
    pub z_plus: bool,
    pub z_min: bool,
}

impl Default for SpawnBoxScene {
    fn default() -> Self {
        Self {
            min: (0, 0, 0),
            max: (0, 0, 0),
            scalable_percentage: 0.0,
            x_plus: true,
            x_min: true,
            y_plus: true,
            y_min: true,
            z_plus: true,
            z_min: true,
        }
    }
}

impl SpawnBoxScene {
    pub fn new(min: (i32, i32, i32), max: (i32, i32, i32)) -> Self {
        let mut scene = Self::default();
        scene.min = min;
        scene.max = max;
        scene
    }

    fn with_scalable(mut self, scalable_percentage: f64) -> Self {
        self.scalable_percentage = scalable_percentage;
        self
    }

    fn with_face_toggles(
        mut self,
        x_min: bool,
        x_plus: bool,
        y_min: bool,
        y_plus: bool,
        z_min: bool,
        z_plus: bool,
    ) -> Self {
        self.x_min = x_min;
        self.x_plus = x_plus;
        self.y_min = y_min;
        self.y_plus = y_plus;
        self.z_min = z_min;
        self.z_plus = z_plus;
        self
    }

    /// Convenience helper that assumes every face should be spawned.
    pub fn make_box_with_scalable(
        min: (i32, i32, i32),
        max: (i32, i32, i32),
        scalable_percentage: f64,
    ) -> Self {
        Self::new(min, max).with_scalable(scalable_percentage)
    }

    pub fn make_flat_ground(x_size: i32, z_size: i32) -> Self{

        super::SpawnBoxScene::make_box_with_scalable(
            (-x_size, 0, -z_size),
            (x_size, 0, 0),
            0.0,
        )
    }

    fn spawn_not_as_scene(&self, world: &mut World, transform: Transform) -> Transform {
        <Self as Scene>::spawn_relative_to_transform(self, world, transform)
    }
}

// --- Scene Implementation ---
impl Scene for SpawnBoxScene {
    //the endpoint is all the max values
    fn get_endpoint(&self) -> Transform {
        Transform::from_xyz(0.0, self.max.1 as f32, self.min.2 as f32)
    }

    fn spawn_as_child(&self, world: &mut World, parent: Entity) {
        spawn_with_children!(world, parent, using(Commands), |(_commands,), parent| {
            let mut rng = StdRng::seed_from_u64(123);
            let mut spawned_positions = HashSet::new();

            for x in self.min.0..=self.max.0 {
                for z in self.min.2..=self.max.2 {
                    for y in self.min.1..=self.max.1 {
                        let on_enabled_face = (x == self.min.0 && self.x_min)
                            || (x == self.max.0 && self.x_plus)
                            || (y == self.min.1 && self.y_min)
                            || (y == self.max.1 && self.y_plus)
                            || (z == self.min.2 && self.z_min)
                            || (z == self.max.2 && self.z_plus);

                        if !on_enabled_face {
                            continue;
                        }

                        if !spawned_positions.insert((x, y, z)) {
                            continue;
                        }

                        let position = Vec3::new(x as f32, y as f32, z as f32);

                        let mut entity =
                            parent.spawn((Transform::from_translation(position), Wall));

                        if rng.random_bool(self.scalable_percentage) {
                            entity.insert(Scalable);
                        }
                    }
                }
            }
        });
    }
}
