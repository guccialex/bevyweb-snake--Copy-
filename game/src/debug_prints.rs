pub use crate::*;
use bevy::camera::prelude::{InheritedVisibility, ViewVisibility};
use bevy::ecs::entity_disabling::Disabled;
use bevy::prelude::ChildOf;
pub use bevy::prelude::*;
use std::collections::HashSet;

pub fn debug_plugin(app: &mut App) {
    app
        //.add_systems(Startup, spawn_indicators_of_coordinates)
        // .add_systems(
        //     PostUpdate,
        //     (
        //         // print_asset_counts_debug,
        //         // print_number_of_components_debug,
        //         // debug_print_visibility_inheritance_violations,
        //         // print_total_number_of_entities_debug,
        //     ),
        // )
        
        ;
}

fn spawn_indicators_of_coordinates(
    mut commands: Commands,
    asset_server: Res<AssetServer>,

    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // spawn the indicators of coordinates
    commands.spawn((
        Transform {
            translation: Vec3::new(0.6, 0.0, 0.0),
            ..default()
        },
        Mesh3d(meshes.add(Cuboid::new(0.2, 0.2, 0.2))),
        MeshMaterial3d(materials.add(Color::srgb(1.0, 0.0, 0.0))),
    ));

    commands.spawn((
        Transform {
            translation: Vec3::new(0.0, 0.6, 0.0),
            ..default()
        },
        Mesh3d(meshes.add(Cuboid::new(0.2, 0.2, 0.2))),
        MeshMaterial3d(materials.add(Color::srgb(0.0, 1.0, 0.0))),
    ));

    commands.spawn((
        Transform {
            translation: Vec3::new(0.0, 0.0, 0.6),
            ..default()
        },
        Mesh3d(meshes.add(Cuboid::new(0.2, 0.2, 0.2))),
        MeshMaterial3d(materials.add(Color::srgb(0.0, 0.0, 1.0))),
    ));
}

/// Print per-frame scene stats: totals and key component counts.
fn print_number_of_components_debug(
    all_entities: Query<Entity>,
    disabled_entities: Query<Entity, With<Disabled>>,
    world: &World,
) {
    // helper to count total and disabled for a component type
    fn count_component<T: Component>(world: &World, entities: &Vec<Entity>) -> (usize) {
        let mut total = 0usize;
        for e in entities.iter() {
            if world.get::<T>(*e).is_some() {
                total += 1;
            }
        }
        (total)
    }

    let all_disabled_entities = disabled_entities.iter().collect::<Vec<_>>();
    let all_enabled_entities = all_entities.iter().collect::<Vec<_>>();

    let total = all_entities.iter().count();

    let cam3d = count_component::<Camera3d>(world, &all_enabled_entities);
    let cam3d_dis = count_component::<Camera3d>(world, &all_disabled_entities);
    let cam2d = count_component::<Camera2d>(world, &all_enabled_entities);
    let cam2d_dis = count_component::<Camera2d>(world, &all_disabled_entities);

    let physical = count_component::<Physical>(world, &all_enabled_entities);
    let physical_dis = count_component::<Physical>(world, &all_disabled_entities);

    let wall = count_component::<Wall>(world, &all_enabled_entities);
    let wall_dis = count_component::<Wall>(world, &all_disabled_entities);

    let pushing_count = count_component::<Pushing>(world, &all_enabled_entities);
    let pushing_dis = count_component::<Pushing>(world, &all_disabled_entities);

    let snake_part = count_component::<SnakePart>(world, &all_enabled_entities);
    let snake_part_dis = count_component::<SnakePart>(world, &all_disabled_entities);

    let have_material =
        count_component::<MeshMaterial3d<StandardMaterial>>(world, &all_enabled_entities);
    let have_material_dis =
        count_component::<MeshMaterial3d<StandardMaterial>>(world, &all_disabled_entities);

    let mesh3d = count_component::<Mesh3d>(world, &all_enabled_entities);
    let mesh3d_dis = count_component::<Mesh3d>(world, &all_disabled_entities);

    let nsc = count_component::<NotShadowCaster>(world, &all_enabled_entities);
    let nsc_dis = count_component::<NotShadowCaster>(world, &all_disabled_entities);

    let nsr = count_component::<NotShadowReceiver>(world, &all_enabled_entities);
    let nsr_dis = count_component::<NotShadowReceiver>(world, &all_disabled_entities);

    let trans = count_component::<Transform>(world, &all_enabled_entities);
    let trans_dis = count_component::<Transform>(world, &all_disabled_entities);

    let gtrans = count_component::<GlobalTransform>(world, &all_enabled_entities);
    let gtrans_dis = count_component::<GlobalTransform>(world, &all_disabled_entities);

    let inv = count_component::<InheritedVisibility>(world, &all_enabled_entities);
    let inv_dis = count_component::<InheritedVisibility>(world, &all_disabled_entities);

    let viewv = count_component::<ViewVisibility>(world, &all_enabled_entities);
    let viewv_dis = count_component::<ViewVisibility>(world, &all_disabled_entities);

    let vis = count_component::<Visibility>(world, &all_enabled_entities);
    let vis_dis = count_component::<Visibility>(world, &all_disabled_entities);

    info!(
        "Scene stats — total: {total}, Transform: {trans} (disabled {trans_dis}), Camera3d: {cam3d} (disabled {cam3d_dis}), Camera2d: {cam2d} (disabled {cam2d_dis}), Physical: {physical} (disabled {physical_dis}), Walls: {wall} (disabled {wall_dis}), Pushing: {pushing_count} (disabled {pushing_dis}), SnakePart: {snake_part} (disabled {snake_part_dis}), HaveMaterial: {have_material} (disabled {have_material_dis}), Mesh3d: {mesh3d} (disabled {mesh3d_dis}), NotShadowCaster: {nsc} (disabled {nsc_dis}), NotShadowReceiver: {nsr} (disabled {nsr_dis}), GlobalTransform: {gtrans} (disabled {gtrans_dis}), InheritedVisibility: {inv} (disabled {inv_dis}), ViewVisibility: {viewv} (disabled {viewv_dis}), Visibility: {vis} (disabled {vis_dis})"
    );
}

fn print_total_number_of_entities_debug(
    all_entities: Query<Entity>,
    world: &World,
    time: Res<Time>,
    mut debug_timer: Local<Timer>,
) {
    // Initialize the timer on first run
    if debug_timer.duration().is_zero() {
        *debug_timer = Timer::from_seconds(1.0, TimerMode::Repeating);
    }

    // Update the timer
    debug_timer.tick(time.delta());

    // Only run the debug code when the timer finishes
    if !debug_timer.just_finished() {
        return;
    }

    let count = all_entities.iter().count();
    info!("Total number of entities: {}", count);

    // Count components across all entities
    let mut component_counts: std::collections::HashMap<String, usize> =
        std::collections::HashMap::new();

    for entity in all_entities.iter() {
        if let Ok(entity_ref) = world.inspect_entity(entity) {
            for component in entity_ref {
                let component_name = component.name().to_string();
                *component_counts.entry(component_name).or_insert(0) += 1;
            }
        }
    }

    // Sort components by count (descending) to see most common first
    let mut sorted_components: Vec<(String, usize)> = component_counts.into_iter().collect();
    sorted_components.sort_by(|a, b| b.1.cmp(&a.1));

    info!("Component distribution (top 15 most common):");
    for (component_name, count) in sorted_components.iter().take(30) {
        let percentage = (*count as f32 / *count as f32) * 100.0;
        info!(
            "  {}: {} entities ({:.1}%)",
            component_name, count, percentage
        );
    }
    info!(
        "  ... and {} total component types",
        sorted_components.len()
    );
}

/// This system finds the entity named "MyPlayer" and prints all of its components.
fn print_snake_parts_debug(
    // Query for the entity we want to inspect.
    query: Query<Entity, With<SnakePart>>,
    // The `World` gives us low-level access to all entities and components.
    world: &World,
) {
    // We'll just grab the first entity from the query for this example.
    if let Some(parent_entity) = query.iter().next() {
        info!("\nComponents for entity {:?}:", parent_entity);

        //print its components
        for component in world.inspect_entity(parent_entity).unwrap() {
            info!("{:#?}", component.name());
        }

        // Get the `Children` component from the parent entity.
        if let Some(children) = world.get::<Children>(parent_entity) {
            info!("It has {} children:", children.len());
            for child_entity in children {
                info!("- Child: {:?}", child_entity);

                // You can now use the `child_entity` ID to get its components from the world,
                // for example, its Name.
                for component in world.inspect_entity(*child_entity).unwrap() {
                    info!("{:#?}", component.name());
                }
            }
        } else {
            info!("Entity {:?} has no children.", parent_entity);
        }
    }
}

/// Debug: print how many materials and meshes are currently loaded.
fn print_asset_counts_debug(materials: Res<Assets<StandardMaterial>>, meshes: Res<Assets<Mesh>>) {
    let material_count = materials.iter().collect::<Vec<_>>().len();
    let mesh_count = meshes.iter().collect::<Vec<_>>().len();
    info!("Assets — StandardMaterial: {material_count}, Mesh: {mesh_count}");
}

fn debug_print_visibility_inheritance_violations(
    world: &World,
    query: Query<(Entity, Option<&ChildOf>), With<InheritedVisibility>>,
    mut logged_children: Local<HashSet<Entity>>,
) {
    let mut current_offenders = HashSet::new();

    for (entity, parent) in query.iter() {
        let Some(parent) = parent else {
            continue;
        };

        let parent_entity = parent.parent();

        if world.get::<InheritedVisibility>(parent_entity).is_some() {
            continue;
        }

        current_offenders.insert(entity);

        if !logged_children.insert(entity) {
            continue;
        }

        info!(
            "Entity {:?} has InheritedVisibility but parent {:?} does not",
            entity, parent_entity
        );

        log_entity_components(world, entity, "child");

        let mut depth = 0usize;
        let mut ancestor = Some(parent_entity);
        let mut visited: HashSet<Entity> = HashSet::new();

        while let Some(current) = ancestor {
            if !visited.insert(current) {
                info!(
                    "Detected hierarchy loop while inspecting ancestors starting at {:?}",
                    current
                );
                break;
            }

            let has_inherited = world.get::<InheritedVisibility>(current).is_some();
            let label = if depth == 0 { "parent" } else { "ancestor" };

            info!(
                "{label} depth {depth} {:?} (InheritedVisibility: {has_inherited})",
                current
            );
            log_entity_components(world, current, label);

            ancestor = world.get::<ChildOf>(current).map(|next| next.parent());
            depth += 1;

            if depth > 16 {
                info!(
                    "Stopping ancestor inspection for {:?} after 16 levels",
                    current
                );
                break;
            }
        }
    }

    logged_children.retain(|entity| current_offenders.contains(entity));
}

fn log_entity_components(world: &World, entity: Entity, label: &str) {
    match world.inspect_entity(entity) {
        Ok(components) => {
            info!("Components on {label} {:?}:", entity);
            for component in components {
                info!("    {}", component.name());
            }
        }
        Err(_) => {
            info!(
                "Unable to inspect components on {label} {:?} (entity no longer exists)",
                entity
            );
        }
    }
}
