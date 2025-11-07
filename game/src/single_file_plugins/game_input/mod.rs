use bevy::prelude::*;

mod action;
mod set_context_action;
mod state;
mod ui;
mod update_key_repeat_rate;

pub use action::GameAction;
pub use set_context_action::SetContextAction;
pub use state::{GameInputSettings, GameInputState};
pub use update_key_repeat_rate::UpdateKeyRepeatRate;

pub fn game_input_plugin(app: &mut App) {
    app.init_resource::<GameInputSettings>()
        .init_resource::<GameInputState>()
        .add_observer(update_key_repeat_rate::update_key_repeat_rate_on_event)
        .add_observer(set_context_action::set_context_action_on_event)
        .add_systems(Startup, ui::setup_onscreen_controls)
        .add_systems(First, update_input_state)
        .add_systems(
            Update,
            (
                ui::sync_onscreen_controls_visibility,
                ui::ui_button_interaction_system,
                ui::update_context_button_label,
            ),
        );
}

fn update_input_state(
    mut state: ResMut<GameInputState>,
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    settings: Res<GameInputSettings>,
) {
    state.update(&keyboard, time.elapsed_secs_f64(), &settings);
}
