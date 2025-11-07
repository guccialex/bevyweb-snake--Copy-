use crate::appearance::BlockAppearance;
use crate::*;
use bevy::prelude::*;
use std::collections::HashMap;

#[derive(Resource)]
pub struct MyAppearanceHandles {
    cube: Handle<Mesh>,
    block_appearances: HashMap<BlockAppearance, Handle<StandardMaterial>>,
    transparent_material: Handle<StandardMaterial>,
}

impl MyAppearanceHandles {
    fn get_cube(&self) -> Handle<Mesh> {
        self.cube.clone()
    }

    pub fn new(
        meshes: &mut ResMut<Assets<Mesh>>,
        materials: &mut ResMut<Assets<StandardMaterial>>,
    ) -> Self {
        let transparent_material = StandardMaterial {
            base_color: Color::srgba(0.0, 0.0, 0.0, 0.0),
            alpha_mode: AlphaMode::Blend,
            ..Default::default()
        };

        Self {
            cube: meshes.add(Mesh::from(Cuboid::new(1.0, 1.0, 1.0))),
            block_appearances: HashMap::new(),
            transparent_material: materials.add(transparent_material),
        }
    }

    pub fn get_handle(
        &mut self,
        asset_server: &Res<AssetServer>,
        materials: &mut ResMut<Assets<StandardMaterial>>,
        block_appearance: BlockAppearance,
    ) -> Handle<StandardMaterial> {
        if block_appearance.is_transparent() {
            return self.transparent_material.clone();
        }

        if let Some(handle) = self.block_appearances.get(&block_appearance) {
            return handle.clone();
        }

        let material_handle = block_appearance.to_material(materials, asset_server);
        self.block_appearances
            .insert(block_appearance, material_handle.clone());

        material_handle
    }

    fn get_handle_with_variant(
        &mut self,
        asset_server: &Res<AssetServer>,
        materials: &mut ResMut<Assets<StandardMaterial>>,
        block_appearance: BlockAppearance,
        is_scalable: bool,
    ) -> Handle<StandardMaterial> {
        let variant = block_appearance.render_variant(is_scalable);
        self.get_handle(asset_server, materials, variant)
    }
}

pub fn init_my_appearance_handles(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let handles = MyAppearanceHandles::new(&mut meshes, &mut materials);
    commands.insert_resource(handles);
}
