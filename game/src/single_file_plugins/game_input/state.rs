use bevy::prelude::*;
use std::collections::HashMap;

use super::action::GameAction;

/// Configuration for key repeat behavior
#[derive(Resource, Debug, Clone, Copy)]
pub struct GameInputSettings {
    pub key_repeat_initial_delay: f64,
    pub key_repeat_rate: f64,
    /// Optional action triggered when the context control is pressed.
    pub context_action: Option<GameAction>,
}

impl Default for GameInputSettings {
    fn default() -> Self {
        Self {
            key_repeat_initial_delay: 0.2,
            key_repeat_rate: 0.1,
            context_action: Some(GameAction::Left),
        }
    }
}

impl GameInputSettings {
    /// Retrieve the currently configured context action, filtering out invalid values.
    #[must_use]
    pub fn current_context_action(&self) -> Option<GameAction> {
        self.context_action
            .filter(|action| *action != GameAction::ContextAction)
    }
}

#[derive(Debug, Clone, Copy)]
struct RepeatState {
    next_repeat_at: f64,
}

#[derive(Default, Debug, Clone, Copy)]
struct ActionState {
    prev: bool,
    repeat: Option<RepeatState>,
    just_pressed: bool,
    ui: bool,
}

impl ActionState {
    fn update(&mut self, pressed: bool, repeats: bool, now: f64, settings: &GameInputSettings) {
        // Handle initial press
        if !self.prev && pressed {
            self.just_pressed = true;
        }

        // Handle repeat logic
        if repeats && pressed {
            if self.repeat.is_none() {
                self.repeat = Some(RepeatState {
                    next_repeat_at: now + settings.key_repeat_initial_delay.max(0.0),
                });
            } else if let Some(state) = &mut self.repeat {
                if now >= state.next_repeat_at {
                    self.just_pressed = true;
                    while state.next_repeat_at <= now {
                        state.next_repeat_at += settings.key_repeat_rate;
                    }
                }
            }
        } else {
            self.repeat = None;
        }

        self.prev = pressed;
    }
}

/// Tracks the state of all game input actions
#[derive(Resource, Debug)]
pub struct GameInputState {
    bindings: HashMap<GameAction, Vec<KeyCode>>,
    per_action: HashMap<GameAction, ActionState>,
}

impl GameInputState {
    /// Check if an action was just pressed this frame
    #[must_use]
    pub fn is_just_pressed(&self, action: GameAction) -> bool {
        self.per_action
            .get(&action)
            .map(|s| s.just_pressed)
            .unwrap_or(false)
    }

    /// Iterate over all actions that were just pressed this frame
    #[must_use]
    pub fn iter_just_pressed_actions(&self) -> impl ExactSizeIterator<Item = GameAction> {
        GameAction::all()
            .iter()
            .filter(|&&a| a != GameAction::ContextAction && self.is_just_pressed(a))
            .copied()
            .collect::<Vec<_>>()
            .into_iter()
    }

    pub(crate) fn set_ui_pressed(&mut self, action: GameAction, pressed: bool) {
        self.per_action
            .entry(action)
            .or_insert_with(ActionState::default)
            .ui = pressed;
    }

    pub(crate) fn clear_ui_overrides(&mut self) {
        for s in self.per_action.values_mut() {
            s.ui = false;
        }
    }

    fn is_action_active(&self, action: GameAction, keyboard: &ButtonInput<KeyCode>) -> bool {
        let kb_pressed = self
            .bindings
            .get(&action)
            .map(|v| v.iter().any(|&k| keyboard.pressed(k)))
            .unwrap_or(false);
        let ui_pressed = self.per_action.get(&action).map(|s| s.ui).unwrap_or(false);
        kb_pressed || ui_pressed
    }

    pub fn update(
        &mut self,
        keyboard: &ButtonInput<KeyCode>,
        now: f64,
        settings: &GameInputSettings,
    ) {
        // Reset frame state
        for s in self.per_action.values_mut() {
            s.just_pressed = false;
        }

        // Update each action
        let context_target = settings.current_context_action();
        let context_pressed = context_target
            .map(|_| self.is_action_active(GameAction::ContextAction, keyboard))
            .unwrap_or(false);

        for &action in &GameAction::all() {
            let mut pressed = self.is_action_active(action, keyboard);
            if Some(action) == context_target {
                pressed |= context_pressed;
            }
            let repeats = action.repeatable();

            self.per_action
                .entry(action)
                .or_insert_with(ActionState::default)
                .update(pressed, repeats, now, settings);
        }
    }
}

impl FromWorld for GameInputState {
    fn from_world(_world: &mut World) -> Self {
        let bindings = GameAction::all()
            .iter()
            .filter_map(|&action| action.default_key().map(|key| (action, vec![key])))
            .collect();

        GameInputState {
            bindings,
            per_action: HashMap::new(),
        }
    }
}
