use bevy::prelude::*;

//observer for game input settings.
//something that checks if the player is in range, and if they are, and it has this component, tell it to update game input settings key repeat rate

#[derive(Event, Clone, Debug)]
pub struct UpdateKeyRepeatRate {
    pub initial_delay: f64,
    pub repeat_rate: f64,
}

use super::GameInputSettings;

pub fn update_key_repeat_rate_on_event(
    update: On<UpdateKeyRepeatRate>,
    mut game_input_settings: ResMut<GameInputSettings>,
) {
    game_input_settings.key_repeat_initial_delay = update.initial_delay;
    game_input_settings.key_repeat_rate = update.repeat_rate;
}
