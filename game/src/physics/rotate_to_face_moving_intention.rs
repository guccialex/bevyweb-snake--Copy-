use crate::{snake::MovingIntention, Direction};
use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;

/// Rotate entities to face the direction of their movement intention.
/// For vertical moves, keep current yaw and pitch up/down accordingly.
pub fn rotate_to_face_moving_intention(mut query: Query<(&mut Transform, &MovingIntention)>) {
    for (mut cur_transform, moving_intention) in query.iter_mut() {
        let target_rotation = match moving_intention.0 {
            Direction::ZPlus | Direction::ZMinus | Direction::XPlus | Direction::XMinus => {
                moving_intention.0.get_quat()
            }
            Direction::YPlus | Direction::YMinus => {
                let (current_yaw, _, _) = cur_transform.rotation.to_euler(EulerRot::YXZ);
                let pitch = if matches!(moving_intention.0, Direction::YPlus) {
                    FRAC_PI_2
                } else {
                    -FRAC_PI_2
                };
                Quat::from_euler(EulerRot::YXZ, current_yaw, pitch, 0.0)
            }
        };

        cur_transform.rotation = target_rotation;
    }
}
