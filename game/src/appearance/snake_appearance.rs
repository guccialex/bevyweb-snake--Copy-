

use crate::*;

#[derive(Debug, Component)]
pub enum SnakeAppearance{
    Sister,
    Father,
}

impl SnakeAppearance{

    pub fn glb_file(&self) -> String{

        match self{
            SnakeAppearance::Sister => "models/snakes/sister.glb".to_string(),
            SnakeAppearance::Father => "models/snakes/father.glb".to_string(),
        }
    }

}



pub fn attach_snake_appearance(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    snake_parts_without_scene: Query<
        (Entity, &SnakeAppearance, Option<&SceneRoot>),
        With<Transform>,
    >,
) {
    for (entity, snake_appearance, scene_root) in snake_parts_without_scene.iter() {
        // If it already has a scene root, skip it
        if scene_root.is_some() {
            continue;
        }

        // Load the appropriate glb file based on the snake appearance type
        let scene = asset_server.load(GltfAssetLabel::Scene(0).from_asset(snake_appearance.glb_file()));

        // Attach the scene root to the entity
        commands.entity(entity).insert(SceneRoot(scene));
    }
}
