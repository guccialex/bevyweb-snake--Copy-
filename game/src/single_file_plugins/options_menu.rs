use bevy::prelude::*;

use crate::DeviceMode;
use crate::RespawnMessage;

#[derive(Component)]
struct OptionsMenuRoot;

#[derive(Component)]
struct OptionsMenuGearButton;

#[derive(Component)]
struct OptionsMenuPanel;

#[derive(Component)]
struct DeviceToggleButton;

#[derive(Component)]
struct DeviceToggleLabel;

#[derive(Component)]
struct RespawnButton;

fn mode_label(mode: DeviceMode) -> String {
    match mode {
        DeviceMode::Desktop => "Mode: Desktop".to_string(),
        DeviceMode::Mobile => "Mode: Mobile".to_string(),
    }
}

fn setup_options_menu(mut commands: Commands, mode: Res<DeviceMode>) {
    // Root anchored to top-right
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(12.0),
                left: Val::Px(12.0),
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Start,
                ..default()
            },
            OptionsMenuRoot,
        ))
        .with_children(|parent| {
            // Gear button
            parent
                .spawn((
                    Button,
                    Node {
                        padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BorderColor::all(Color::BLACK),
                    BorderRadius::all(Val::Px(10.0)),
                    BackgroundColor(Color::srgba(0.15, 0.15, 0.15, 0.8)),
                    OptionsMenuGearButton,
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new("⚙"),
                        TextFont {
                            font_size: 18.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.9, 0.9, 0.9)),
                    ));
                });

            // Panel (hidden by default)
            parent
                .spawn((
                    Node {
                        display: Display::None,
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(8.0),
                        margin: UiRect::top(Val::Px(8.0)),
                        padding: UiRect::all(Val::Px(8.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BorderColor::all(Color::BLACK),
                    BorderRadius::all(Val::Px(10.0)),
                    BackgroundColor(Color::srgba(0.10, 0.10, 0.10, 0.9)),
                    OptionsMenuPanel,
                ))
                .with_children(|panel| {
                    // Toggle device type
                    panel
                        .spawn((
                            Button,
                            Node {
                                padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                                border: UiRect::all(Val::Px(2.0)),
                                ..default()
                            },
                            BorderColor::all(Color::BLACK),
                            BorderRadius::all(Val::Px(8.0)),
                            BackgroundColor(Color::srgba(0.15, 0.15, 0.15, 0.8)),
                            DeviceToggleButton,
                        ))
                        .with_children(|button| {
                            button.spawn((
                                Text::new(mode_label(*mode)),
                                TextFont {
                                    font_size: 16.0,
                                    ..default()
                                },
                                TextColor(Color::srgb(0.9, 0.9, 0.9)),
                                DeviceToggleLabel,
                            ));
                        });

                    // Respawn to checkpoint
                    panel
                        .spawn((
                            Button,
                            Node {
                                padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                                border: UiRect::all(Val::Px(2.0)),
                                ..default()
                            },
                            BorderColor::all(Color::BLACK),
                            BorderRadius::all(Val::Px(8.0)),
                            BackgroundColor(Color::srgba(0.15, 0.15, 0.15, 0.8)),
                            RespawnButton,
                        ))
                        .with_children(|button| {
                            button.spawn((
                                Text::new("Respawn to checkpoint"),
                                TextFont {
                                    font_size: 16.0,
                                    ..default()
                                },
                                TextColor(Color::srgb(0.9, 0.9, 0.9)),
                            ));
                        });
                });
        });
}

fn gear_interactions(
    mut gear_q: Query<&Interaction, (With<OptionsMenuGearButton>, Changed<Interaction>)>,
    mut panel_q: Query<&mut Node, With<OptionsMenuPanel>>,
    mut bg_q: Query<&mut BackgroundColor, With<OptionsMenuGearButton>>,
) {
    let Ok(interaction) = gear_q.single_mut() else {
        return;
    };
    for mut panel in &mut panel_q {
        if *interaction == Interaction::Pressed {
            // Toggle panel visibility
            panel.display = match panel.display {
                Display::None => Display::Flex,
                _ => Display::None,
            };
        }
    }
    if let Ok(mut bg) = bg_q.single_mut() {
        *bg = match *interaction {
            Interaction::Pressed => BackgroundColor(Color::srgba(0.2, 0.4, 0.8, 0.9)),
            Interaction::Hovered => BackgroundColor(Color::srgba(0.25, 0.25, 0.25, 0.9)),
            Interaction::None => BackgroundColor(Color::srgba(0.15, 0.15, 0.15, 0.8)),
        };
    }
}

fn device_toggle_interactions(
    mut q: Query<
        (&Interaction, &mut BackgroundColor),
        (Changed<Interaction>, With<DeviceToggleButton>),
    >,
    mut device_mode: ResMut<DeviceMode>,
) {
    for (interaction, mut bg) in &mut q {
        match *interaction {
            Interaction::Pressed => {
                *device_mode = match *device_mode {
                    DeviceMode::Desktop => DeviceMode::Mobile,
                    DeviceMode::Mobile => DeviceMode::Desktop,
                };
                *bg = BackgroundColor(Color::srgba(0.2, 0.4, 0.8, 0.9));
            }
            Interaction::Hovered => {
                *bg = BackgroundColor(Color::srgba(0.25, 0.25, 0.25, 0.9));
            }
            Interaction::None => {
                *bg = BackgroundColor(Color::srgba(0.15, 0.15, 0.15, 0.8));
            }
        }
    }
}

fn refresh_device_mode_label(
    device_mode: Res<DeviceMode>,
    mut q: Query<&mut Text, With<DeviceToggleLabel>>,
) {
    if !device_mode.is_changed() {
        return;
    }
    for mut text in &mut q {
        text.0 = mode_label(*device_mode);
    }
}

fn respawn_button_interactions(
    mut q: Query<(&Interaction, &mut BackgroundColor), (Changed<Interaction>, With<RespawnButton>)>,
    mut ev_respawn: MessageWriter<RespawnMessage>,
) {
    for (interaction, mut bg) in &mut q {
        match *interaction {
            Interaction::Pressed => {
                ev_respawn.write(RespawnMessage);
                *bg = BackgroundColor(Color::srgba(0.2, 0.4, 0.8, 0.9));
            }
            Interaction::Hovered => {
                *bg = BackgroundColor(Color::srgba(0.25, 0.25, 0.25, 0.9));
            }
            Interaction::None => {
                *bg = BackgroundColor(Color::srgba(0.15, 0.15, 0.15, 0.8));
            }
        }
    }
}

pub fn options_menu_plugin(app: &mut App) {
    app.add_systems(Startup, setup_options_menu).add_systems(
        Update,
        (
            gear_interactions,
            device_toggle_interactions,
            refresh_device_mode_label,
            respawn_button_interactions,
        ),
    );
}
