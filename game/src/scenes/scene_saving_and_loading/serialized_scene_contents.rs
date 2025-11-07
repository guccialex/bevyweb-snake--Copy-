use crate::*;
use bevy::prelude::*;
use std::collections::HashMap;

use super::constants::*;

#[derive(Resource, Default)]
pub struct SerializedSceneContents {
    pub scenes: HashMap<String, String>,
}

#[derive(Resource)]
struct SceneLoadingState {
    index_handle: Option<Handle<TextAsset>>,
    pending_scenes: HashMap<String, Handle<TextAsset>>,
}

impl Default for SceneLoadingState {
    fn default() -> Self {
        Self {
            index_handle: None,
            pending_scenes: HashMap::new(),
        }
    }
}

pub fn custom_spawned_scenes_plugin(app: &mut App) {
    app.init_resource::<SerializedSceneContents>()
        .init_resource::<SceneLoadingState>()
        .add_systems(Startup, load_index_file)
        .add_systems(Update, (load_scenes_from_index, load_scene_contents));
}

fn load_index_file(mut state: ResMut<SceneLoadingState>, asset_server: Res<AssetServer>) {
    let path = format!("{}/{}", CUSTOM_SPAWNED_SCENES_PATH, INDEX_FILE_NAME);
    state.index_handle = Some(asset_server.load(path));
}

fn load_scenes_from_index(
    mut state: ResMut<SceneLoadingState>,
    asset_server: Res<AssetServer>,
    texts: Res<Assets<TextAsset>>,
) {
    let Some(handle) = &state.index_handle else {
        return;
    };

    let Some(index_text) = texts.get(handle) else {
        return;
    };

    for scene_name in index_text
        .contents
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let path = format!(
            "{}/{}{}",
            CUSTOM_SPAWNED_SCENES_PATH, scene_name, SCENE_FILE_EXTENSION
        );
        let handle = asset_server.load(path);
        state.pending_scenes.insert(scene_name.to_string(), handle);
    }

    state.index_handle = None;
}

fn load_scene_contents(
    mut contents: ResMut<SerializedSceneContents>,
    mut state: ResMut<SceneLoadingState>,
    texts: Res<Assets<TextAsset>>,
) {
    state.pending_scenes.retain(|name, handle| {
        if let Some(text) = texts.get(handle) {
            contents.scenes.insert(name.clone(), text.contents.clone());
            false
        } else {
            true
        }
    });
}
