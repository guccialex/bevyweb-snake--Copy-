use bevy::prelude::*;

use super::{action::GameAction, state::GameInputSettings};

mod constants;
mod controls;

pub use controls::{
    setup_onscreen_controls, sync_onscreen_controls_visibility, ui_button_interaction_system,
};

/// Marker component for the root UI controls container
#[derive(Component)]
pub struct UiControlsRoot;

/// Component that associates a UI button with a game action
#[derive(Component)]
pub struct OnscreenAction(pub GameAction);

/// Marker component for the context button text (which updates dynamically)
#[derive(Component)]
pub struct ContextButtonText;

/// System that updates the context button label based on the current context action
pub fn update_context_button_label(
    settings: Res<GameInputSettings>,
    mut texts: Query<&mut Text, With<ContextButtonText>>,
) {
    if !settings.is_changed() && !settings.is_added() {
        return;
    }

    let label = settings
        .current_context_action()
        .map(|action| action.label())
        .unwrap_or("Ctx");

    for mut text in &mut texts {
        *text = Text::new(label);
    }
}
