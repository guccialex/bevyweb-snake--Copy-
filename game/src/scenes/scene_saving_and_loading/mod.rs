use bevy::prelude::*;

mod constants;

mod serialized_scene_contents;
pub use serialized_scene_contents::SerializedSceneContents;

mod saving;
pub use saving::SaveEntity;
pub use saving::SaveSerializedScene;

mod loading;
pub use loading::LoadSerializedScene;

pub fn scene_saving_and_loading_plugin(app: &mut App) {
    app.add_plugins(serialized_scene_contents::custom_spawned_scenes_plugin)
        .add_plugins(saving::scene_saving_plugin)
        .add_plugins(loading::scene_loading_plugin);
}
