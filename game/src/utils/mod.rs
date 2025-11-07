use crate::*;

use bevy::ecs::system::{SystemParam, SystemState};
use bevy::prelude::*;

use std::collections::HashSet;

pub mod broad_cell;
pub mod collect_mesh_entries;
pub mod direction;
mod narrow_cell;
pub mod pointcloud;
pub mod ray_cube_intersection;
pub mod requests;
pub mod voxels;
pub use narrow_cell::NarrowCell;

pub use broad_cell::BroadCell;
pub use direction::Direction;

//pub mod meshes;
pub mod cube_meshes;

// 1D spline embedded in 3D space and helpers
pub mod spline;
pub use spline::Spline;

mod owned_relationship;
pub use owned_relationship::{OwnedByRelationship, OwnsRelationship};

mod alpha_calculation;
pub use alpha_calculation::AlphaCalculation;

pub fn snakes_to_snake_heads(snakes: Query<&Snake>) -> HashSet<Entity> {
    let snake_heads = snakes
        .iter()
        .map(|x| x.snake_chain.first().cloned())
        .flatten()
        .collect::<HashSet<_>>();
    return snake_heads;
}

pub fn snakes_to_snake_tails(snakes: Query<&Snake>) -> HashSet<Entity> {
    let snake_tails = snakes
        .iter()
        .map(|x| x.snake_chain.last().cloned())
        .flatten()
        .collect::<HashSet<_>>();
    return snake_tails;
}

//update snake to have the entities that are in it's chain
//except the head and the tail are colored grey (the head to symbolize that you cant turn directly around)
//(the tail to symbolize, you cant climb it, because it wont be there next tick, so you cant actually climb it)
pub fn get_as_color(first: Color, second: Color, t: f32) -> Color {
    let first: Srgba = first.into();
    let second: Srgba = second.into();
    Color::srgb(
        first.red + (second.red - first.red) * t,
        first.green + (second.green - first.green) * t,
        first.blue + (second.blue - first.blue) * t,
    )
}
