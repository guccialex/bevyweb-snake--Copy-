




mod dialogue;
pub use dialogue::DialogueIdentifier;
pub use dialogue::DialogueComponent;
pub use dialogue::DialogueComponentTextDisplayUpdated;

mod text_display;
pub use text_display::UpdateEntityTextDisplay;



use crate::*;

mod fps;



/// Main text display plugin that registers both entity text display and FPS counter
pub fn text_plugin(app: &mut App) {
    app.add_plugins((
        text_display::text_display_plugin,
        fps::fps_text_display_plugin,
        dialogue::dialogue_plugin,
    ))
    ;
}

