use crate::physics::{Scalable, Wall};
use bevy::prelude::*;

mod my_appearance_handles;
use my_appearance_handles::init_my_appearance_handles;
pub use my_appearance_handles::MyAppearanceHandles;

mod attach_appearances;
pub use attach_appearances::CreateDebugSceneOriginAppearance;
use attach_appearances::*;

mod block_appearance;
pub use block_appearance::{BlockAppearance, BlockMaterial, MeshOrMaterialChanged, Translucence};

mod snake_appearance;
use snake_appearance::attach_snake_appearance;

mod maintain_block_appearance;
pub fn appearance_plugin(app: &mut App) {
    app.add_systems(Startup, init_my_appearance_handles)
        .add_plugins(maintain_block_appearance::maintain_block_appearance_plugin)
        .add_systems(
            Update,
            (
                //attach_debug_scene_origin_appearance,
                attach_mesh_and_material_to_fruit,
                remove_mesh_from_disabled,
                attach_block_appearance_to_walls,
                attach_snake_appearance,
            ),
        );
}



/*
When the material isn't set it just uses default material

How does material change? if no material is set. it depends on what it's closest to

for each material, get the scalable and non-scalable version a mapping between each.


how do i deal with appearances?
each block has its own material which determines what material to use

systems that add those materials to the blocks, that have a "just added" thing attached to them, or something, or not
no, actually just query for blocks which dont have a material on htem, add it, hten attach a "mesh or material changed" component

BlockAppearance

*/



pub fn attach_block_appearance_to_walls(
    mut commands: Commands,
    entities: Query<(Entity, Option<&Scalable>), (With<Wall>, Or<(With<MeshOrMaterialChanged>, Without<BlockAppearance>)>, Or<(With<crate::Disabled>, Without<crate::Disabled>)> )>,
) {

    for (entity, is_scalable) in entities.iter() {

        if let Ok(mut entity_commands) = commands.get_entity(entity) {


            let block_material = if is_scalable.is_some(){
                BlockMaterial::Gold
            }
            else{
                BlockMaterial::Concrete
            };


            let block_appearance = BlockAppearance{
                block_material,
                translucence: Translucence::Opaque,
            };

            entity_commands
                .insert((
                    block_appearance
                ));

        }
    }
}
