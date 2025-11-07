use bevy::prelude::*;

use super::{action::GameAction, state::GameInputSettings};

/// Event to dynamically change which action is triggered by the context button
#[derive(Event, Clone, Debug)]
pub struct SetContextAction {
    pub action: Option<GameAction>,
}

pub fn set_context_action_on_event(
    event: On<SetContextAction>,
    mut settings: ResMut<GameInputSettings>,
) {
    settings.context_action = event.action.filter(|a| *a != GameAction::ContextAction);
}
