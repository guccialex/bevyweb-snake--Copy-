// Bevy 0.17
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureFormat, TextureUsages};
use std::collections::HashMap;

// ===== RESOURCE =====

/// Resource that manages render-to-texture materials built from an offscreen 2D pass.
#[derive(Resource, Default)]
pub struct TextMaterialResource {
    /// Maps text strings to their material handles.
    materials: HashMap<String, Handle<StandardMaterial>>,
    /// Tracks the offscreen scene roots for cleanup.
    roots: HashMap<String, Entity>,
    /// Tracks texture handles for each text string.
    textures: HashMap<String, Handle<Image>>,
}

impl TextMaterialResource {
    /// Gets or creates a material for the given text key.
    pub fn get_or_create_material(
        &mut self,
        text: &str,
        commands: &mut Commands,
        materials: &mut ResMut<Assets<StandardMaterial>>,
        images: &mut ResMut<Assets<Image>>,
    ) -> Handle<StandardMaterial> {
        if let Some(mat) = self.materials.get(text) {
            return mat.clone();
        }

        let (material, texture, root) = create_render_to_texture_material(
            text,
            commands,
            materials,
            images,
        );

        self.materials.insert(text.to_string(), material.clone());
        self.textures.insert(text.to_string(), texture);
        self.roots.insert(text.to_string(), root);

        material
    }

    /// Gets a material if it exists.
    pub fn get_material(&self, text: &str) -> Option<Handle<StandardMaterial>> {
        self.materials.get(text).cloned()
    }

    /// Cleans up unused materials (call this periodically if needed).
    pub fn cleanup_unused(
        &mut self,
        commands: &mut Commands,
        materials: &Assets<StandardMaterial>,
    ) {
        let mut to_remove = Vec::new();

        for (text, mat_handle) in &self.materials {
            if materials.get(mat_handle).is_none() {
                to_remove.push(text.clone());
            }
        }

        for text in to_remove {
            if let Some(root) = self.roots.remove(&text) {
                commands.entity(root).despawn();
            }
            self.materials.remove(&text);
            self.textures.remove(&text);
        }
    }
}

// ===== PLUGIN =====

pub fn text_material_plugin(app: &mut App) {
    app.init_resource::<TextMaterialResource>();
}

// ===== HELPERS =====

fn create_render_to_texture_material(
    text: &str,
    commands: &mut Commands,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    images: &mut ResMut<Assets<Image>>,
) -> (Handle<StandardMaterial>, Handle<Image>, Entity) {
    let size = Extent3d {
        width: 512,
        height: 512,
        ..default()
    };

    // Create the texture that will be rendered to
    let mut image = Image::new_fill(
        size,
        bevy::render::render_resource::TextureDimension::D2,
        &[0, 0, 0, 0],  // Transparent background
        TextureFormat::Bgra8UnormSrgb,
        bevy::asset::RenderAssetUsages::default(),
    );
    
    // Set texture usage flags for render target
    image.texture_descriptor.usage =
        TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::RENDER_ATTACHMENT;

    let image_handle = images.add(image);

    // Create the offscreen camera that renders to the texture
    let texture_camera = commands.spawn((
        Camera2d,
        Camera {
            order: -1,  // Render before main camera
            target: image_handle.clone().into(),
            clear_color: Color::NONE.into(),  // Transparent background
            ..default()
        },
    )).id();

    // Create UI hierarchy that will be rendered to the texture
    let root = commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(Color::NONE),  // Transparent background
        UiTargetCamera(texture_camera),  // This tells the UI to render to our offscreen camera
    ))
    .with_children(|parent| {
        parent.spawn((
            Text::new(text),
            TextFont {
                font_size: 60.0,
                ..default()
            },
            TextColor(Color::BLACK),
            TextLayout::new_with_justify(Justify::Center),
        ));
    })
    .id();

    // Create material that uses the rendered texture
    let material = materials.add(StandardMaterial {
        base_color_texture: Some(image_handle.clone()),
        alpha_mode: AlphaMode::Blend,  // Enable transparency
        unlit: true,  // No lighting so we see the texture clearly
        ..default()
    });

    (material, image_handle, root)
}
