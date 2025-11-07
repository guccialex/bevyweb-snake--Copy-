use bevy::prelude::*;

use crate::DeviceMode;

use super::constants::*;
use crate::single_file_plugins::game_input::{action::GameAction, state::GameInputState};

use super::{ContextButtonText, OnscreenAction, UiControlsRoot};

fn spawn_button_row(
    parent: &mut bevy::ecs::relationship::RelatedSpawnerCommands<'_, ChildOf>,
    actions: &[GameAction],
) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(UI_GAP),
            ..default()
        })
        .with_children(|row| {
            for &action in actions {
                row.spawn((
                    Button,
                    Node {
                        width: Val::Px(BUTTON_SIZE),
                        height: Val::Px(BUTTON_SIZE),
                        border: UiRect::all(Val::Px(BUTTON_BORDER)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BorderColor::all(Color::BLACK),
                    BorderRadius::all(Val::Px(BUTTON_RADIUS)),
                    BackgroundColor(NORMAL_BUTTON),
                    OnscreenAction(action),
                ))
                .with_children(|button| {
                    let mut text_cmd = button.spawn((
                        Text::new(action.label()),
                        TextFont {
                            font_size: BUTTON_FONT_SIZE,
                            ..default()
                        },
                        TextColor(Color::srgb(0.9, 0.9, 0.9)),
                    ));
                    if action == GameAction::ContextAction {
                        text_cmd.insert(ContextButtonText);
                    }
                });
            }
        });
}

pub fn setup_onscreen_controls(mut commands: Commands, device_mode: Res<DeviceMode>) {
    let initial_visibility = if matches!(*device_mode, DeviceMode::Mobile) {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                position_type: PositionType::Absolute,
                ..default()
            },
            UiControlsRoot,
            initial_visibility,
        ))
        .with_children(|root| {
            // Right side: movement controls
            root.spawn(Node {
                position_type: PositionType::Absolute,
                right: Val::Px(UI_MARGIN),
                bottom: Val::Px(UI_MARGIN),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(UI_GAP),
                ..default()
            })
            .with_children(|dpad| {
                spawn_button_row(dpad, &[GameAction::Up]);
                spawn_button_row(
                    dpad,
                    &[GameAction::Left, GameAction::Down, GameAction::Right],
                );
            });

            // Left side: camera controls
            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: Val::Px(UI_MARGIN),
                bottom: Val::Px(UI_MARGIN),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(UI_GAP),
                ..default()
            })
            .with_children(|actions_col| {
                spawn_button_row(
                    actions_col,
                    &[GameAction::ToggleCameraPitch, GameAction::ToggleZoom],
                );
                spawn_button_row(
                    actions_col,
                    &[GameAction::TurnCameraLeft, GameAction::TurnCameraRight],
                );
                spawn_button_row(actions_col, &[GameAction::ContextAction]);
            });
        });
}

pub fn sync_onscreen_controls_visibility(
    device_mode: Res<DeviceMode>,
    mut root_q: Query<&mut Visibility, With<UiControlsRoot>>,
    mut state: ResMut<GameInputState>,
) {
    let target = if matches!(*device_mode, DeviceMode::Mobile) {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };

    for mut vis in &mut root_q {
        if *vis != target {
            *vis = target;
            if matches!(target, Visibility::Hidden) {
                state.clear_ui_overrides();
            }
        }
    }
}

pub fn ui_button_interaction_system(
    mut q: Query<
        (
            &Interaction,
            &mut BackgroundColor,
            &mut BorderColor,
            &OnscreenAction,
        ),
        (Changed<Interaction>, With<Button>),
    >,
    mut state: ResMut<GameInputState>,
    device_mode: Res<DeviceMode>,
) {
    if !matches!(*device_mode, DeviceMode::Mobile) {
        state.clear_ui_overrides();
        return;
    }

    for (interaction, mut bg, mut border, OnscreenAction(action)) in &mut q {
        let pressed = matches!(*interaction, Interaction::Pressed);
        *bg = if pressed {
            PRESSED_BUTTON
        } else {
            NORMAL_BUTTON
        }
        .into();
        *border = if pressed {
            BorderColor::all(Color::srgb(1.0, 0.0, 0.0))
        } else {
            BorderColor::all(Color::BLACK)
        };
        state.set_ui_pressed(*action, pressed);
    }
}
