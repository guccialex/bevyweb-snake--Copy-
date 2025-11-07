use crate::*;
use bevy::prelude::*;

/// Attach this component to any entity to make it despawn after a certain number of player steps.
/// Each time the player takes a step, this counter decrements. When it reaches 0, the entity despawns.
#[derive(Component, Debug)]
pub struct StepsUntilDespawn(pub i32);

impl StepsUntilDespawn {
    /// Create a new countdown with the specified number of steps.
    pub fn new(steps: i32) -> Self {
        Self(steps.max(0))
    }
}

/// Marker component for the UI element displaying the countdown.
#[derive(Component)]
struct StepCountdownUI;

/// Decrement all step countdowns when the player takes a step.
/// A "step" is defined as a frame where the PlayerControlled entity receives a MovingIntention.
fn decrement_countdowns_on_player_step(
    mut countdowns: Query<&mut StepsUntilDespawn>,
    player_step: Query<(), (With<PlayerControlled>, Added<MovingIntention>)>,
) {
    // Check if the player took a step this frame
    if player_step.is_empty() {
        return;
    }

    // Decrement all active countdowns
    for mut countdown in &mut countdowns {
        countdown.0 = countdown.0.saturating_sub(1);
    }
}

/// Despawn entities whose step countdown has reached zero.
fn despawn_entities_with_zero_countdown(
    mut commands: Commands,
    countdowns: Query<(Entity, &StepsUntilDespawn)>,
) {
    for (entity, countdown) in &countdowns {
        if countdown.0 <= 0 {
            commands.entity(entity).despawn();
        }
    }
}

/// Maintain a UI element showing the most urgent (lowest) countdown.
/// Positioned in the top-right corner of the screen.
fn sync_countdown_ui(
    mut commands: Commands,
    countdowns: Query<&StepsUntilDespawn>,
    mut ui_query: Query<(Entity, &mut Text), With<StepCountdownUI>>,
) {
    // Find the minimum countdown value (most urgent)
    let min_countdown = countdowns.iter().map(|c| c.0).min();

    match min_countdown {
        Some(steps) => {
            let text_content = format!("Steps: {}", steps);

            // Update existing UI or create new one
            if let Some((_entity, mut text)) = ui_query.iter_mut().next() {
                if text.as_str() != text_content {
                    *text = Text::new(text_content);
                }
            } else {
                // Spawn new UI element
                commands.spawn((
                    Text::new(text_content),
                    TextFont {
                        font_size: 64.0,
                        ..default()
                    },
                    TextColor(Color::srgb(1.0, 1.0, 1.0)),
                    Node {
                        position_type: PositionType::Absolute,
                        top: Val::Px(8.0),
                        right: Val::Px(8.0),
                        ..default()
                    },
                    StepCountdownUI,
                ));
            }
        }
        None => {
            // No active countdowns - remove UI if it exists
            if let Some((entity, _)) = ui_query.iter_mut().next() {
                commands.entity(entity).despawn();
            }
        }
    }
}

/// Plugin to register the step countdown system.
pub fn step_countdown_plugin(app: &mut App) {
    app.add_systems(
        Update,
        (
            decrement_countdowns_on_player_step,
            despawn_entities_with_zero_countdown,
            sync_countdown_ui,
        )
            .chain(),
    );
}
