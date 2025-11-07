



use crate::*;

mod dialogue_component;
pub use dialogue_component::*;
mod dialogue_identifier;
pub use dialogue_identifier::*;

/// Main text display plugin that registers both entity text display and FPS counter
pub fn dialogue_plugin(app: &mut App) {
    app
    // .add_observer(update_dialogue_component_text_display)
    // .add_systems(Update, (attach_triggers_to_dialogue_data, update_displayed_text, advance_dialogue_on_input) )
    ;
}

