use crate::*;
use bevy::prelude::*;

use super::constants::*;

#[derive(Resource, Debug)]
pub enum ItemToPlace {
    UnscalableWall,
    ScalableWall,
    Fruit,
    EmptySpace,
}

impl ItemToPlace {
    pub fn spawn(&self, mut commands: Commands, transform: Transform, part_of_scene: PartOfScene) {
        let mut entity = commands.spawn((
            SaveEntity,
            transform,
            DeleteEntitiesOverlappingWith,
            part_of_scene,
        ));

        match self {
            ItemToPlace::UnscalableWall => {
                entity.insert(Wall);
            }
            ItemToPlace::ScalableWall => {
                entity.insert((Wall, Scalable));
            }
            ItemToPlace::Fruit => {
                entity.insert(Fruit);
            }
            ItemToPlace::EmptySpace => {}
        }
    }

    fn cycle(&self) -> ItemToPlace {
        match self {
            ItemToPlace::UnscalableWall => ItemToPlace::ScalableWall,
            ItemToPlace::ScalableWall => ItemToPlace::Fruit,
            ItemToPlace::Fruit => ItemToPlace::EmptySpace,
            ItemToPlace::EmptySpace => ItemToPlace::UnscalableWall,
        }
    }

    fn label(&self) -> &'static str {
        match self {
            ItemToPlace::UnscalableWall => "Unscalable Wall",
            ItemToPlace::ScalableWall => "Scalable Wall",
            ItemToPlace::Fruit => "Fruit",
            ItemToPlace::EmptySpace => "Empty Space",
        }
    }
}

#[derive(Component)]
pub struct ItemToPlaceText;

pub fn item_to_place_plugin(app: &mut App) {
    app.insert_resource(ItemToPlace::UnscalableWall)
        .add_systems(OnEnter(GameMode::Editing), spawn_ui_text)
        .add_systems(
            Update,
            (cycle_item_on_key, update_ui_text).run_if(in_state(GameMode::Editing)),
        );
}

fn cycle_item_on_key(keyboard: Res<ButtonInput<KeyCode>>, mut item: ResMut<ItemToPlace>) {
    if keyboard.just_pressed(KeyCode::KeyG) {
        *item = item.cycle();
        info!("Switched to: {:?}", *item);
    }
}

fn spawn_ui_text(mut commands: Commands, item: Res<ItemToPlace>) {
    commands.spawn((
        DespawnOnExit(GameMode::Editing),
        ItemToPlaceText,
        Text::new(format!("Placing: {}", item.label())),
        TextFont {
            font_size: UI_FONT_SIZE_LARGE,
            ..default()
        },
        TextColor(Color::WHITE),
        TextLayout::new_with_justify(Justify::Right),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(UI_PADDING),
            right: Val::Px(UI_PADDING),
            ..default()
        },
    ));
}

fn update_ui_text(item: Res<ItemToPlace>, mut q: Query<&mut Text, With<ItemToPlaceText>>) {
    if !item.is_changed() {
        return;
    }
    for mut text in &mut q {
        *text = Text::new(format!("Placing: {}", item.label()));
    }
}
