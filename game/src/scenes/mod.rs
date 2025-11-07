use bevy::prelude::*;
use std::sync::Arc;

use crate::*;

mod scene;
pub use scene::Scene;

mod scenes;
use scenes::*;

mod create_random_on_input;

pub mod scene_editing_plugin;

mod spawner_of_scene;
use spawner_of_scene::spawner_of_scene_plugin;

mod scene_saving_and_loading;
pub use scene_saving_and_loading::*;

// use scene_saving_and_loading::scene_saving_and_loading_plugin;
// pub use scene_saving_and_loading::LoadSerializedScene;
// mod custom_spawned_scenes;
// pub use custom_spawned_scenes::CustomSpawnedAssets;

#[derive(Component, Hash, PartialEq, Eq, Clone, Debug, PartialOrd, Ord)]
#[require(CreateDebugSceneOriginAppearance)]
pub struct SceneOriginPoint {
    pub name: String,
}

#[derive(Component, Hash, PartialEq, Eq, Clone, Debug)]
pub struct PartOfScene(pub Entity);

#[derive(Resource)]
pub struct GameSceneOrder(pub Vec<Arc<dyn Scene>>, Transform);

impl GameSceneOrder {
    pub fn default() -> Self {
        let mut list: Vec<Arc<dyn Scene>> = vec![
            
            // Arc::new(OutrunDemonsToIglooScene),


            // Arc::new(TrialScene{number:1}),
            // Arc::new(TrialScene{number:2}),
            // Arc::new(TrialScene{number:3}),

            // Arc::new(TailEaterScene),
            // Arc::new(HumanTrialScene),

            // Arc::new(StartScene { variant: 0 }),
            // Arc::new(ClimbTubeScene {
            //     height: 10,
            //     square_size: 5,
            // }),

            // Arc::new(StartScene ),
            // Arc::new(TrialScene { number: 0 }),
            Arc::new(TailEaterScene),
            // Arc::new(TrialScene { number: 1 }),
            // Arc::new(TrialScene { number: 2 }),

            
            // Arc::new(TreeScene),

            // Arc::new(ScaleRandomlyPatternedWallScene {
            //     height: 10,
            //     floor_width: 5,
            //     floor_length: 10,
            // }),
            // Arc::new(SpawnBoxScene {
            //     min: (-10, 0, -10),k
            //     max: (10, 0, 10),
            //     scalable_percentage: 0.3,
            // }),
            // Arc::new(MoseyUpwardsScene {
            //     height: 15,
            //     square_size: 7,
            // }),
            // Arc::new(TrialScene { number: 0 }),
            // Arc::new(TrialScene { number: 1 }),
            // Arc::new(TrialScene { number: 2 }),
        ];


        //make the nuclear family scene
        //a flat ground, get to the school
        //


        for x in GetAcrossScene::default_challenge() {
            list.push(Arc::new(x));
        }

        // for x in GetAcrossScene::default_height_challenge() {
        //     list.push(Arc::new(x));
        // }

        Self(list, Transform::default())
    }





    //function for pop_from_front
    fn pop_from_front(&mut self) -> Option<Arc<dyn Scene>> {
        if self.0.is_empty() {
            None
        } else {
            Some(self.0.remove(0))
        }
    }
}

pub fn scene_plugin(app: &mut App) {
    app.add_plugins(spawner_of_scene_plugin)
        .add_plugins(scene_saving_and_loading_plugin)
        .insert_resource(GameSceneOrder::default())
        .add_systems(Update, (call_scene_system_for_triggered))
        .add_systems(Update, (update_load_next_scene_mesh_position))
        .add_systems(Startup, (create_load_next_scene_mesh));
}

fn update_load_next_scene_mesh_position(
    game_scene_order: Res<GameSceneOrder>,
    mut load_next_scene_mesh: Query<&mut Transform, With<LoadNextSceneMesh>>,
) {
    if let Ok(mut mesh_transform) = load_next_scene_mesh.single_mut() {
        let target = &game_scene_order.1;
        mesh_transform.translation = target.translation;
        mesh_transform.rotation = target.rotation;
        mesh_transform.scale = target.scale;
    }
}

#[derive(Component)]
pub struct LoadNextSceneMesh;

fn create_load_next_scene_mesh(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let parent_mesh = meshes.add(Cuboid::new(0.5, 0.5, 0.5));
    let parent_material = materials.add(Color::srgba(1.0, 0.0, 1.0, 1.0));

    let parent = commands
        .spawn((
            Transform::default(),
            MeshMaterial3d(parent_material),
            Mesh3d(parent_mesh),
            LoadNextSceneMesh,
        ))
        .id();

    let child_mesh = meshes.add(Cuboid::new(0.2, 0.2, 0.2));
    let child_material = materials.add(Color::srgba(1.0, 0.5, 0.0, 1.0));

    let child = commands
        .spawn((
            MeshMaterial3d(child_material),
            Mesh3d(child_mesh),
            Transform::from_xyz(0.0, 0.0, -0.5),
        ))
        .id();

    commands.entity(parent).add_child(child);
}

const LOAD_TRIGGER_DISTANCE: f32 = 30.0;

fn call_scene_system_for_triggered(world: &mut World) {
    let mut system_state: SystemState<(
        ResMut<GameSceneOrder>,
        Query<&Transform, With<PlayerControlled>>,
    )> = SystemState::new(world);

    let (mut game_scene_order, players) = system_state.get_mut(world);

    let mut to_spawn: Option<(Transform, Arc<dyn Scene>)> = None;

    for player_transform in players.iter() {
        let distance = player_transform
            .translation
            .distance(game_scene_order.1.translation);

        if distance > LOAD_TRIGGER_DISTANCE {
            continue;
        }

        if let Some(scene) = game_scene_order.pop_from_front() {
            let endpoint = game_scene_order.1.clone() * scene.get_endpoint();

            info!("Loading scene: {:?}", scene);
            to_spawn = Some((game_scene_order.1.clone(), scene));

            game_scene_order.1 = endpoint;

            break;
        }
    }

    if let Some((loader_transform, scene)) = to_spawn {
        scene.spawn_relative_to_transform(world, loader_transform);
    }
}
