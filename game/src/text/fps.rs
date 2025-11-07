use bevy::{
    color::palettes::css::GOLD,
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    prelude::*,
};

// Marker to identify the FPS UI span within the text tree
#[derive(Component)]
struct FpsText;

pub fn fps_text_display_plugin(app: &mut App) {
    app.add_plugins(FrameTimeDiagnosticsPlugin::default())
        .add_systems(Startup, fps_startup)
        .add_systems(Update, fps_text_update_system);
}

fn fps_startup(mut commands: Commands, _existing_2d: Query<Entity, With<Camera2d>>) {
    // FPS text with a label and a colored numeric span
    commands
        .spawn((
            Text::new("FPS: "),
            TextFont {
                font_size: 42.0,
                ..default()
            },
        ))
        .with_child((
            TextSpan::default(),
            (
                TextFont {
                    font_size: 33.0,
                    ..default()
                },
                TextColor(GOLD.into()),
            ),
            FpsText,
        ));
}

fn fps_text_update_system(
    diagnostics: Res<DiagnosticsStore>,
    mut query: Query<&mut TextSpan, With<FpsText>>,
    mut recent_fps: Local<Vec<f32>>, // retain a small window for smoothing
) {
    for mut span in &mut query {
        if let Some(fps) = diagnostics.get(&FrameTimeDiagnosticsPlugin::FPS) {
            if let Some(current) = fps.smoothed() {
                recent_fps.push(current as f32);
                if recent_fps.len() > 10 {
                    recent_fps.remove(0);
                }

                let avg: f32 = recent_fps.iter().copied().sum::<f32>() / (recent_fps.len() as f32);
                **span = format!("{avg:.2}");
            }
        }
    }
}
