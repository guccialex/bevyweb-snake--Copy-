use bevy::prelude::Color;

/// Background color for normal (unpressed) buttons
pub const NORMAL_BUTTON: Color = Color::srgba(0.15, 0.15, 0.15, 0.20);

/// Background color for pressed buttons
pub const PRESSED_BUTTON: Color = Color::srgba(0.35, 0.75, 0.35, 0.50);

/// Outer margin from screen edges
pub const UI_MARGIN: f32 = 8.0;

/// Gap between UI elements
pub const UI_GAP: f32 = 6.0;

/// Button width and height
pub const BUTTON_SIZE: f32 = 65.0;

/// Button border width
pub const BUTTON_BORDER: f32 = 3.0;

/// Button border radius
pub const BUTTON_RADIUS: f32 = 6.0;

/// Button text font size
pub const BUTTON_FONT_SIZE: f32 = 28.0;
