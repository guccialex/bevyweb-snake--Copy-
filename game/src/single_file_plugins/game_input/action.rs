use bevy::input::keyboard::KeyCode;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameAction {
    Up,
    Down,
    Left,
    Right,
    Ascend,
    Descend,
    TurnCameraLeft,
    TurnCameraRight,
    ToggleCameraPitch,
    ToggleZoom,
    Respawn,
    Advance,
    ContextAction,
}

impl GameAction {
    /// Returns the UI label for this action
    #[inline]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Up => "^",
            Self::Down => "v",
            Self::Left => "<",
            Self::Right => ">",
            Self::Ascend => "Asc",
            Self::Descend => "Desc",
            Self::TurnCameraLeft => "TL",
            Self::TurnCameraRight => "TR",
            Self::ToggleCameraPitch => "Pitch",
            Self::ToggleZoom => "Zoom",
            Self::Respawn => "R",
            Self::Advance => "Ent",
            Self::ContextAction => "Ctx",
        }
    }

    /// Returns whether this action supports key repeat
    #[inline]
    pub const fn repeatable(self) -> bool {
        matches!(self, Self::Up | Self::Down | Self::Left | Self::Right)
    }

    /// Returns whether this is a movement action (directional input)
    #[inline]
    pub const fn is_movement(self) -> bool {
        matches!(self, Self::Up | Self::Down | Self::Left | Self::Right)
    }

    /// Returns the default key binding for this action
    #[inline]
    pub const fn default_key(self) -> Option<KeyCode> {
        match self {
            Self::Up => Some(KeyCode::ArrowUp),
            Self::Down => Some(KeyCode::ArrowDown),
            Self::Left => Some(KeyCode::ArrowLeft),
            Self::Right => Some(KeyCode::ArrowRight),
            Self::TurnCameraLeft => Some(KeyCode::KeyQ),
            Self::TurnCameraRight => Some(KeyCode::KeyE),
            Self::ToggleCameraPitch => Some(KeyCode::KeyW),
            Self::ToggleZoom => Some(KeyCode::Digit2),
            Self::Respawn => Some(KeyCode::KeyR),
            Self::Advance => Some(KeyCode::Enter),
            Self::ContextAction => Some(KeyCode::Space),
            // Context-only actions have no default key binding
            Self::Ascend | Self::Descend => None,
        }
    }

    /// Returns all actions in a canonical order
    pub const fn all() -> [Self; 13] {
        [
            Self::Up,
            Self::Down,
            Self::Left,
            Self::Right,
            Self::Ascend,
            Self::Descend,
            Self::TurnCameraLeft,
            Self::TurnCameraRight,
            Self::ToggleCameraPitch,
            Self::ToggleZoom,
            Self::Respawn,
            Self::Advance,
            Self::ContextAction,
        ]
    }
}
