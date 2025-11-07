use crate::*;
use bevy::prelude::*;

// control the game character
fn tick_advance_timer(mut timer: ResMut<WorldAdvanceTimer>, time: Res<Time>) {
    timer.0.tick(time.delta());
}

#[derive(Resource)]
pub struct WorldAdvanceTimer(pub Timer);

pub fn advancement_timer_plugin(app: &mut App) {
    app.insert_resource(WorldAdvanceTimer(Timer::from_seconds(
        0.2,
        TimerMode::Repeating,
    )))
    .add_systems(
        Update,
        (tick_advance_timer,).run_if(in_state(GameState::Playing)),
    );
}
