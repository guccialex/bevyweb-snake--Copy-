use super::*;
use crate::Direction;

#[derive(Debug, Clone)]
pub struct SpawnLineScene {
    pub length: i32,
    pub direction: Direction,
    pub thickness: i32,
    pub scalable: bool,
}

impl SpawnLineScene {
    pub fn new(length: i32, direction: Direction, thickness: i32) -> Self {
        Self {
            length,
            direction,
            thickness,
            scalable: false,
        }
    }

    pub fn new_thin(length: i32, direction: Direction) -> Self {
        Self {
            length,
            direction,
            thickness: 1,
            scalable: false,
        }
    }

    pub fn make_scalable(mut self) -> Self {
        self.scalable = true;
        self
    }
}

// --- Scene Implementation ---
impl Scene for SpawnLineScene {
    fn get_endpoint(&self) -> Transform {
        let direction = self.direction.to_vec3();
        let distance = self.length.abs().max(1) as f32;

        Transform::from_translation(direction * distance)
    }

    fn spawn_as_child(&self, world: &mut World, parent: Entity) {
        let direction = self.direction.to_vec3();
        let steps = self.length.abs().max(1);
        let lateral = lateral_direction(self.direction).to_vec3();
        let thickness = self.thickness.max(1);

        spawn_with_children!(world, parent, using(Commands), |(_commands,), parent| {
            // Keep offset 0 intact, balancing width across both sides with any leftover on the default side.
            let start_offset = -((thickness - 1) / 2);

            for offset_index in 0..thickness {
                let lateral_offset = lateral * (start_offset + offset_index) as f32;
                for step in 0..steps {
                    let position = direction * step as f32 + lateral_offset;
                    let mut x = parent.spawn((Transform::from_translation(position), Wall));
                    if self.scalable {
                        x.insert(Scalable);
                    }
                }
            }
        });
    }
}

fn lateral_direction(direction: Direction) -> Direction {
    match direction {
        Direction::ZPlus | Direction::ZMinus => Direction::XPlus,
        Direction::XPlus | Direction::XMinus => Direction::ZPlus,
        Direction::YPlus | Direction::YMinus => Direction::XPlus,
    }
}
