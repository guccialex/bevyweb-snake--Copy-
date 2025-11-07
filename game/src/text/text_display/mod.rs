
use bevy::prelude::*;

mod entity_text_plugin;
mod text_material_plugin;

// Re-export public types
pub use text_material_plugin::TextMaterialResource;

/// Main text display plugin that registers both entity text display and FPS counter
pub fn text_display_plugin(app: &mut App) {
    app.add_plugins((
        text_material_plugin::text_material_plugin,
        entity_text_plugin::entity_text_plugin,
    ));
}

use bevy::prelude::*;


//FIGURE OUT WHAT THE API OF THE TEXT DISPLAY IS AND ONLY EXPOSE THAT
//id like it to be a component with a string for what text is displayed, and then that gets displayed


/// Message to add or remove text display from entities
#[derive(Message, Clone)]
pub struct UpdateEntityTextDisplay {
    pub entity: Entity,
    pub text: Option<String>,
}

/// Marker component for the text quad child
#[derive(Component)]
struct TextQuad;

/// Component to mark entities that should display text above them
#[derive(Component, Clone)]
struct EntityDisplayingText(pub String);

