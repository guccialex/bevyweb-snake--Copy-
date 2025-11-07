use bevy::image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor};
use bevy::math::Affine2;
use bevy::prelude::*;

#[derive(Component, Default)]
pub struct MeshOrMaterialChanged;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Component)]
#[require(MeshOrMaterialChanged)]
pub struct BlockAppearance {
    pub block_material: BlockMaterial,
    pub translucence: Translucence,
}

impl BlockAppearance {
    pub const fn is_transparent(&self) -> bool {
        matches!(self.translucence, Translucence::Transparent)
    }

    pub const fn is_opaque(&self) -> bool {
        matches!(self.translucence, Translucence::Opaque)
    }

    pub fn to_material(
        &self,
        materials: &mut ResMut<Assets<StandardMaterial>>,
        asset_server: &Res<AssetServer>,
    ) -> Handle<StandardMaterial> {
        let mut material = self
            .block_material
            .create_material_get_handle(materials, asset_server);

        material
    }

    pub fn from_color(color: Color) -> Self {
        BlockAppearance {
            block_material: BlockMaterial::from_color(color),
            translucence: Translucence::Opaque,
        }
    }

    pub const fn render_variant(mut self, is_scalable: bool) -> Self {
        if is_scalable {
            self
        } else {
            self.block_material = BlockMaterial::Concrete;
            self
        }
    }
}

impl Default for BlockAppearance {
    fn default() -> Self {
        BlockAppearance {
            block_material: BlockMaterial::default(),
            translucence: Translucence::default(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum BlockMaterial {
    Color(i32, i32, i32),
    Gold,
    Concrete,
    Snow,
}

impl BlockMaterial {
    fn create_material_get_handle(
        &self,
        materials: &mut ResMut<Assets<StandardMaterial>>,
        asset_server: &Res<AssetServer>,
    ) -> Handle<StandardMaterial> {
        if let Some(glb_material) = self.glb_material(asset_server) {
            return glb_material;
        }

        let mut to_return = StandardMaterial {
            metallic: 0.0,
            perceptual_roughness: 0.9,
            alpha_mode: AlphaMode::Opaque,
            ..Default::default()
        };

        if let BlockMaterial::Color(r, g, b) = self {
            to_return.base_color =
                Color::srgba(*r as f32 / 255.0, *g as f32 / 255.0, *b as f32 / 255.0, 1.0);
        };

        if let Some(texture) = self.texture_image(asset_server) {
            to_return.base_color = Color::WHITE;
            to_return.base_color_texture = Some(texture);
        }

        if let Some(depth_texture) = self.get_depth_image(asset_server) {
            to_return.depth_map = Some(depth_texture);
            to_return.parallax_depth_scale = 0.01;
            to_return.max_parallax_layer_count = 32.0;
        }

        let material_handle = materials.add(to_return);

        material_handle
    }

    fn load_image_with_mirror_repeat(asset_server: &AssetServer, path: String) -> Handle<Image> {
        asset_server.load_with_settings(path, |s: &mut _| {
            *s = ImageLoaderSettings {
                sampler: ImageSampler::Descriptor(ImageSamplerDescriptor {
                    address_mode_u: ImageAddressMode::MirrorRepeat,
                    address_mode_v: ImageAddressMode::MirrorRepeat,
                    ..default()
                }),
                ..default()
            };
        })
    }

    fn texture_image(&self, asset_server: &Res<AssetServer>) -> Option<Handle<Image>> {
        match self {
            BlockMaterial::Snow => Some("textures/snow.png".to_string()),
            _ => None,
        }
        .map(|path| Self::load_image_with_mirror_repeat(asset_server, path))
    }

    fn get_depth_image(&self, asset_server: &Res<AssetServer>) -> Option<Handle<Image>> {
        Some(Self::load_image_with_mirror_repeat(
            asset_server,
            "textures/cube_depth.png".to_string(),
        ))
    }

    fn glb_material(&self, asset_server: &Res<AssetServer>) -> Option<Handle<StandardMaterial>> {
        match self {
            BlockMaterial::Gold => Some("textures/gold_cube.glb".to_string()),
            BlockMaterial::Concrete => Some("textures/concrete_cube.glb".to_string()),
            _ => None,
        }
        .map(|path| {
            asset_server.load(
                GltfAssetLabel::Material {
                    index: 0,
                    is_scale_inverted: false,
                }
                .from_asset(path),
            )
        })
    }

    pub fn from_color(color: Color) -> Self {
        let srgba = color.to_srgba();
        let clamp255 = |v: f32| -> i32 {
            let clamped = if v < 0.0 {
                0.0
            } else if v > 1.0 {
                1.0
            } else {
                v
            };
            (clamped * 255.0 + 0.5) as i32
        };
        BlockMaterial::Color(
            clamp255(srgba.red),
            clamp255(srgba.green),
            clamp255(srgba.blue),
        )
    }
}

impl Default for BlockMaterial {
    fn default() -> Self {
        // BlockMaterial::Color(100, 0, 255)
        BlockMaterial::Snow
        //BlockMaterial::Gold

        // BlockMaterial::Concrete
    }
}

//how to do translucence?
//it updates, it removes the block from the old mesh (by masking, instead of mesh editing, that way it's not so slow)
//and then renders in a new mesh
//when it adds back, it unmasks it?
//the mesh keeps track of what blocks it has that are masked

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Translucence {
    Opaque,
    Alpha75,
    Alpha50,
    Alpha25,
    Transparent,
}

impl Translucence {
    pub const fn is_opaque(&self) -> bool {
        matches!(self, Translucence::Opaque)
    }

    pub const fn to_alpha(&self) -> f32 {
        match self {
            Translucence::Opaque => 1.0,
            Translucence::Alpha75 => 0.75,
            Translucence::Alpha50 => 0.5,
            Translucence::Alpha25 => 0.25,
            Translucence::Transparent => 0.0,
        }
    }

    pub fn from_float(alpha: f32) -> Self {
        let a = if alpha.is_finite() {
            alpha.clamp(0.0, 1.0)
        } else {
            0.0
        };

        if a >= 0.875 {
            Self::Opaque
        } else if a >= 0.625 {
            Self::Alpha75
        } else if a >= 0.375 {
            Self::Alpha50
        } else if a >= 0.125 {
            Self::Alpha25
        } else {
            Self::Transparent
        }
    }
}

impl Default for Translucence {
    fn default() -> Self {
        Translucence::Opaque
    }
}
