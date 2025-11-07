use crate::utils::collect_mesh_entries::collect_mesh_entries;
use crate::utils::pointcloud::{build_pointcloud_from_components, ColoredPoint};
use crate::*;
use bevy::asset::LoadState;
use bevy::pbr::{MeshMaterial3d, StandardMaterial};
use bevy::prelude::*;

//this tags the entity with sceneroot or mesh as physical
#[derive(Component)]
pub struct PhysicalMesh {
    //if the blocks are visible on this
    pub blocks_visible: bool,
}

impl PhysicalMesh {
    pub fn new(blocks_visible: bool) -> Self {
        Self { blocks_visible }
    }
}

#[derive(Resource)]
pub struct HowLongSinceLoaded(std::collections::HashMap<Entity, u8>);

// get all entities that have physical mesh component just added, and add the blocks for them
// if its removed, remove all the entities associated with it

pub fn physical_mesh_plugin(app: &mut App) {
    app
        // .add_systems(
        //     Update,
        //     (
        //         check_scene_load_state,
        //         tick_scene_ready_state,
        //     ),
        // )
        .insert_resource(HowLongSinceLoaded(std::collections::HashMap::new()))
        .add_systems(PostUpdate, convert_to_mesh_blocks);
}

fn convert_to_mesh_blocks(world: &mut World) {
    // Track all entities with PhysicalMesh each tick (not just newly added)
    let mut entity_and_sceneroot_q =
        world.query_filtered::<(Entity, &SceneRoot), With<PhysicalMesh>>();
    let entity_and_sceneroot_q = entity_and_sceneroot_q
        .iter(world)
        .map(|(e, s)| (e, s.clone()))
        .collect::<Vec<_>>();

    for (entity, sceneroot) in entity_and_sceneroot_q {
        let asset_server = world.resource::<AssetServer>();
        let load_state = asset_server.get_load_state(&sceneroot.0);

        // Only proceed once the scene is loaded
        match load_state {
            Some(LoadState::Loaded) => {}
            Some(LoadState::Failed(error)) => {
                warn!("Failed to load scene {:?}: {:?}", sceneroot.0, error);
                continue;
            }
            _ => {
                continue;
            }
        }

        // Increment ticks-since-loaded and gate conversion until >= 3
        let mut ticks_since_loaded = world.resource_mut::<HowLongSinceLoaded>();
        let entry = ticks_since_loaded.0.entry(entity).or_insert(0);
        *entry = entry.saturating_add(1);
        if *entry < 3 {
            continue;
        }

        info!("Converting scene root {:?} to blocks", sceneroot.0);

        let mesh_entries: Vec<(Mesh3d, MeshMaterial3d<StandardMaterial>, GlobalTransform)> =
            collect_mesh_entries(world, entity);
        info!("Collected {} mesh entries", mesh_entries.len());

        let points: Vec<ColoredPoint> = build_pointcloud_from_components(world, &mesh_entries);
        info!("Point cloud vertex count: {}", points.len());

        let blocks = ColoredPoint::merge_to_cells(&points);
        info!("creating {} cells", blocks.len());

        let entities = world
            .spawn_batch(blocks.iter().cloned().map(|(cell, color)| {
                let mut block_appearance = BlockAppearance::from_color(color);

                (
                    Wall,
                    Transform::from_translation(cell.to_position()),
                    Scalable,
                    block_appearance,
                )
            }))
            .collect::<Vec<_>>();

        //remove physical mesh component to avoid reprocessing
        world.entity_mut(entity).remove::<PhysicalMesh>();
        world.entity_mut(entity).insert(Visibility::Hidden);

        //cleanup tick counter entry for this entity
        world.resource_mut::<HowLongSinceLoaded>().0.remove(&entity);
    }
}
