use std::f32::consts::PI;

use bevy::prelude::{Quat, Vec3};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    XPlus,
    XMinus,
    YPlus,
    YMinus,
    ZPlus,
    ZMinus,
}

impl Direction {
    pub fn to_vec3(&self) -> Vec3 {
        match self {
            Direction::XPlus => Vec3::new(1.0, 0.0, 0.0),
            Direction::XMinus => Vec3::new(-1.0, 0.0, 0.0),
            Direction::YPlus => Vec3::new(0.0, 1.0, 0.0),
            Direction::YMinus => Vec3::new(0.0, -1.0, 0.0),
            Direction::ZPlus => Vec3::new(0.0, 0.0, 1.0),
            Direction::ZMinus => Vec3::new(0.0, 0.0, -1.0),
        }
    }

    pub fn get_quat(&self) -> Quat {
        match self {
            Direction::ZPlus => Quat::from_rotation_y(PI),
            Direction::ZMinus => Quat::from_rotation_y(0.0),
            Direction::XPlus => Quat::from_rotation_y(-PI / 2.0),
            Direction::XMinus => Quat::from_rotation_y(PI / 2.0),
            Direction::YPlus => Quat::from_rotation_x(PI / 2.0),
            Direction::YMinus => Quat::from_rotation_x(-PI / 2.0),
        }
    }

    pub fn cycle_lateral(&mut self) {
        let next = match self {
            Direction::XPlus => Direction::ZMinus,
            Direction::ZMinus => Self::XMinus,
            Direction::XMinus => Direction::ZPlus,
            Direction::ZPlus => Direction::XPlus,
            _ => Direction::XPlus,
        };
        *self = next;
    }
}
