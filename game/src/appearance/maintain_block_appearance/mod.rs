use bevy::prelude::*;

mod block_rendering_mapping;
mod config;
mod mesh;
mod systems;
mod types;
mod uv_mapping;

use block_rendering_mapping::BlockRenderingMapping;
use systems::maintain_merged_mesh_invariant;

pub use types::{BlockMeshIndex, BlockRendering, BlockRenderingID};

pub fn maintain_block_appearance_plugin(app: &mut App) {
    app.init_resource::<BlockRenderingMapping>()
        .add_systems(Update, maintain_merged_mesh_invariant);
}
