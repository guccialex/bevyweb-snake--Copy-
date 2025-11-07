use bevy::prelude::*;

use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct NarrowCell {
    x: i32,
    y: i32,
    z: i32,
}

impl NarrowCell {
    pub fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }

    pub fn get_manhattan_distance(&self, other: &NarrowCell) -> i32 {
        (self.x - other.x).abs() + (self.y - other.y).abs() + (self.z - other.z).abs()
    }

    pub fn from_position(pos: Vec3) -> Self {
        Self {
            x: pos.x.round() as i32,
            y: pos.y.round() as i32,
            z: pos.z.round() as i32,
        }
    }
    pub fn to_position(&self) -> Vec3 {
        Vec3::new(self.x as f32, self.y as f32, self.z as f32)
    }

    // Compatibility helpers for prior VoxelPos-style API
    pub fn to_vec3(&self) -> Vec3 {
        self.to_position()
    }
    pub fn from_vec3(v: Vec3) -> Self {
        Self::from_position(v)
    }

    pub fn x(&self) -> i32 {
        self.x
    }
    pub fn y(&self) -> i32 {
        self.y
    }
    pub fn z(&self) -> i32 {
        self.z
    }

    pub fn neighbors6(&self) -> [NarrowCell; 6] {
        [
            NarrowCell::new(self.x + 1, self.y, self.z),
            NarrowCell::new(self.x - 1, self.y, self.z),
            NarrowCell::new(self.x, self.y + 1, self.z),
            NarrowCell::new(self.x, self.y - 1, self.z),
            NarrowCell::new(self.x, self.y, self.z + 1),
            NarrowCell::new(self.x, self.y, self.z - 1),
        ]
    }

    pub fn are_transforms_in_the_same_cell(t1: &Transform, t2: &Transform) -> bool {
        let pos1 = t1.translation;
        let pos2 = t2.translation;
        pos1.x.round() == pos2.x.round()
            && pos1.y.round() == pos2.y.round()
            && pos1.z.round() == pos2.z.round()
    }
}

impl From<Vec3> for NarrowCell {
    fn from(v: Vec3) -> Self {
        NarrowCell::from_vec3(v)
    }
}

impl From<NarrowCell> for Vec3 {
    fn from(v: NarrowCell) -> Self {
        v.to_vec3()
    }
}
