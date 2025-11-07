use bevy::audio::{AudioPlayer, PlaybackMode, PlaybackSettings, Volume};
use bevy::prelude::*;

const BACKGROUND_TRACK: &str = "sounds/windless_slopes.ogg";

pub fn audio_plugin(app: &mut App) {
    app.add_systems(Update, ensure_background_track);
}

fn ensure_background_track(
    asset_server: Res<AssetServer>,
    mut commands: Commands,
    audio_players: Query<Entity, With<AudioPlayer>>,
) {
    if audio_players.iter().next().is_some() {
        return;
    }

    commands.spawn((
        AudioPlayer::new(asset_server.load(BACKGROUND_TRACK)),
        PlaybackSettings {
            mode: PlaybackMode::Despawn,
            speed: 2.0,
            volume: Volume::Linear(0.1),
            ..Default::default()
        },
    ));
}
