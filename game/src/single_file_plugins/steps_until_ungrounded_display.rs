use bevy::prelude::*;

use crate::single_file_plugins::billboard::{BillBoardOf, BillBoards};
use crate::*;

#[derive(Message)]
pub struct StepsUntilSnakeUngroundedEvent(pub Entity, pub Option<usize>);

#[derive(Resource)]
pub struct GroundedLeftAssetHandles {
    handles: std::collections::HashMap<usize, Handle<StandardMaterial>>,
    invisible_handle: Handle<StandardMaterial>,
}
impl GroundedLeftAssetHandles {
    fn get_handle(&self, number: Option<usize>) -> Option<Handle<StandardMaterial>> {
        let mut toreturn = None;
        if let Some(number) = number {
            toreturn = self.handles.get(&number).cloned();
        }

        toreturn
    }

    fn create(
        asset_server: Res<AssetServer>,
        mut materials: ResMut<Assets<StandardMaterial>>,
    ) -> Self {
        let mut list = std::collections::HashMap::new();

        for x in 0..8 {
            let string = format!("textures/grounded_left_{}.png", x);
            let texture = asset_server.load(string);
            let mat: Handle<StandardMaterial> = materials.add(StandardMaterial {
                base_color_texture: Some(texture),
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                cull_mode: None, // show both sides
                ..default()
            });

            list.insert(x, mat);
        }

        let invisible_handle = StandardMaterial {
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            cull_mode: None, // show both sides
            ..default()
        };
        let invisible_handle: Handle<StandardMaterial> = materials.add(invisible_handle);

        GroundedLeftAssetHandles {
            handles: list,
            invisible_handle,
        }
    }
}

pub fn steps_until_ungrounded_display_plugin(app: &mut App) {
    app.add_message::<StepsUntilSnakeUngroundedEvent>()
        .add_systems(Startup, setup_grounded_left_asset_handles)
        .add_systems(
            Update,
            (
                spawn_steps_until_ungrounded_indicator_billboard,
                update_steps_until_ungrounded_material,
            ),
        );
}

fn setup_grounded_left_asset_handles(
    mut commands: Commands,
    mut materials: ResMut<Assets<StandardMaterial>>,
    asset_server: Res<AssetServer>,
) {
    commands.insert_resource(GroundedLeftAssetHandles::create(asset_server, materials));
}

fn spawn_steps_until_ungrounded_indicator_billboard(
    mut commands: Commands,
    new_players: Query<Entity, (With<PlayerControlled>, Without<BillBoards>)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    asset_server: Res<AssetServer>,
) {
    for player in new_players.iter() {
        let card: Handle<Mesh> = meshes.add(Rectangle::new(0.5, 0.5));

        let texture = asset_server.load("textures/grounded_left_7.png");
        let mat: Handle<StandardMaterial> = materials.add(StandardMaterial {
            base_color_texture: Some(texture),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            ..default()
        });

        let _billboard_entity = commands
            .spawn((
                Transform::default(),
                BillBoardOf {
                    target: player,
                    offset: Vec3::new(0.5, 1.0, 0.0),
                },
                Mesh3d(card),
                MeshMaterial3d(mat),
                Visibility::Hidden,
            ))
            .id();
    }
}

fn update_steps_until_ungrounded_material(
    mut events: MessageReader<StepsUntilSnakeUngroundedEvent>,
    snakes: Query<&Snake>,
    billboarding_query: Query<(Entity, &BillBoards)>,
    mut billboards_query: Query<(Entity, &mut MeshMaterial3d<StandardMaterial>), With<BillBoardOf>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
    mut grounded_left_asset_handles: Res<GroundedLeftAssetHandles>,
) {
    for event in events.read() {
        if let Ok(_snake) = snakes.get(event.0) {
            for (_entity, billboards) in billboarding_query.iter() {
                for billboard_entity in billboards.get_billboards().clone() {
                    if let Ok((billboard_entity, mut billboard_material)) =
                        billboards_query.get_mut(billboard_entity)
                    {
                        if let Some(asset_handle) = grounded_left_asset_handles.get_handle(event.1)
                        {
                            commands
                                .entity(billboard_entity)
                                .insert(Visibility::Visible);
                            *billboard_material = MeshMaterial3d(asset_handle);
                        } else {
                            commands.entity(billboard_entity).insert(Visibility::Hidden);
                            *billboard_material = MeshMaterial3d(
                                grounded_left_asset_handles.invisible_handle.clone(),
                            );
                        }
                    }
                }
            }
        }
    }
}
