use crate::*;
use bevy::prelude::*;

use super::constants::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SceneOriginSummary {
    pub entity: Entity,
    pub name: String,
}

#[derive(Resource, Clone, Debug, Default)]
pub struct SceneOriginPointsResource {
    pub origins: Vec<SceneOriginSummary>,
    pub current: Option<usize>,
}

impl SceneOriginPointsResource {
    pub fn current_entity(&self) -> Option<Entity> {
        self.current
            .and_then(|index| self.origins.get(index))
            .map(|entry| entry.entity)
    }

    pub fn current_name(&self) -> Option<&str> {
        self.current
            .and_then(|index| self.origins.get(index))
            .map(|entry| entry.name.as_str())
    }

    fn refresh(&mut self, origins_query: &Query<(Entity, &SceneOriginPoint)>) {
        let mut new_origins: Vec<SceneOriginSummary> = origins_query
            .iter()
            .map(|(entity, origin)| SceneOriginSummary {
                entity,
                name: origin.name.clone(),
            })
            .collect();

        new_origins.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.entity.cmp(&b.entity)));

        if self.origins == new_origins {
            if self.current.is_none() && !self.origins.is_empty() {
                self.current = Some(0);
            }
            return;
        }

        let previous_entity = self.current_entity();
        self.origins = new_origins;

        self.current = previous_entity
            .and_then(|entity| {
                self.origins
                    .iter()
                    .position(|entry| entry.entity == entity)
            })
            .or_else(|| if self.origins.is_empty() { None } else { Some(0) });
    }

    fn cycle_next(&mut self) {
        if self.origins.is_empty() {
            warn!("No SceneOriginPoints available to cycle");
            return;
        }

        self.current = Some(match self.current {
            Some(current) => (current + 1) % self.origins.len(),
            None => 0,
        });
    }
}

#[derive(Component)]
struct SceneOriginLabel;

pub fn all_scene_origin_points_plugin(app: &mut App) {
    app.init_resource::<SceneOriginPointsResource>()
        .add_systems(OnEnter(GameMode::Editing), spawn_ui_label)
        .add_systems(
            Update,
            (refresh_origins, cycle_origin_on_key, update_ui_label)
                .chain()
                .run_if(in_state(GameMode::Editing)),
        );
}

fn refresh_origins(
    mut state: ResMut<SceneOriginPointsResource>,
    query: Query<(Entity, &SceneOriginPoint)>,
) {
    state.refresh(&query);
}

fn cycle_origin_on_key(keyboard: Res<ButtonInput<KeyCode>>, mut state: ResMut<SceneOriginPointsResource>) {
    if keyboard.just_pressed(KeyCode::KeyL) {
        state.cycle_next();
    }
}

fn spawn_ui_label(mut commands: Commands, state: Res<SceneOriginPointsResource>) {
    let label_text = format_label(&state);

    commands.spawn((
        DespawnOnExit(GameMode::Editing),
        SceneOriginLabel,
        Text::new(label_text),
        TextFont {
            font_size: UI_FONT_SIZE_MEDIUM,
            ..default()
        },
        TextColor(Color::WHITE),
        TextLayout::new_with_justify(Justify::Left),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(UI_PADDING),
            bottom: Val::Px(UI_PADDING),
            ..default()
        },
    ));
}

fn update_ui_label(state: Res<SceneOriginPointsResource>, mut q: Query<&mut Text, With<SceneOriginLabel>>) {
    if !state.is_changed() {
        return;
    }

    let label_text = format_label(&state);
    for mut text in &mut q {
        *text = Text::new(label_text.clone());
    }
}

fn format_label(state: &SceneOriginPointsResource) -> String {
    state
        .current_name()
        .map(|name| format!("Scene Origin: {}", name))
        .unwrap_or_else(|| "Scene Origin: None".to_string())
}
