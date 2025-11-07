//! Particle component and shared render assets.
use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// Component marking a particle and holding its velocity.
#[derive(Component, Debug, Clone, Copy)]
#[require(LinearVelocity)]
pub struct Particle;

#[derive(Component, Debug, Clone, Default, Copy)]
pub struct LinearVelocity(pub Vec3);

/// Cached wind used to reduce per-frame trig work.
#[derive(Component, Debug, Clone, Default, Copy)]
pub struct WindCache(pub Vec3);

/// Shared mesh + material used by all particle entities.
#[derive(Resource, Clone)]
pub struct ParticleAssets {
    pub mesh: Handle<Mesh>,
    pub material: Handle<StandardMaterial>,
}

/// Create a small unlit billboarded circle from a quad + alpha texture.
pub fn init_particle_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let mesh = meshes.add(Rectangle::new(1.0, 1.0));

    // Procedurally generate a small circular alpha texture so particles render as circles.
    // This avoids loading an external asset and enables alpha masking for cheaper blending.
    let tex_w: u32 = 64;
    let tex_h: u32 = 64;
    let mut data = Vec::with_capacity((tex_w * tex_h * 4) as usize);
    let cx = (tex_w as f32 - 1.0) * 0.5;
    let cy = (tex_h as f32 - 1.0) * 0.5;
    let r = cx.min(cy) - 0.5; // radius in pixels
    let r2 = r * r;
    for y in 0..tex_h {
        for x in 0..tex_w {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let inside = (dx * dx + dy * dy) <= r2;
            // White color with alpha set for a crisp circular mask
            let (r, g, b, a) = if inside {
                (255, 255, 255, 255)
            } else {
                (255, 255, 255, 0)
            };
            data.push(r);
            data.push(g);
            data.push(b);
            data.push(a);
        }
    }

    let size3d = Extent3d {
        width: tex_w,
        height: tex_h,
        depth_or_array_layers: 1,
    };
    let image = Image::new_fill(
        size3d,
        TextureDimension::D2,
        &data,
        TextureFormat::Rgba8UnormSrgb,
        // Make the texture available in both main and render worlds
        RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
    );
    let image_handle = images.add(image);

    let material = materials.add(StandardMaterial {
        base_color_texture: Some(image_handle),
        unlit: true,
        // Mask avoids per-pixel blending/sorting and is fine with a hard alpha edge
        alpha_mode: AlphaMode::Mask(0.5),
        // Render both sides so quads remain visible from any angle
        cull_mode: None,
        ..default()
    });

    commands.insert_resource(ParticleAssets { mesh, material });
}
