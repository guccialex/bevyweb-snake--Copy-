// entity_text.rs
use bevy::prelude::*;

// ===== TYPES =====
use super::text_material_plugin::TextMaterialResource;
use super::*;

// ===== PLUGIN =====
pub fn entity_text_plugin(app: &mut App) {
    app.add_message::<UpdateEntityTextDisplay>()
        .add_systems(
            Update,
            (
                handle_update_text_display_events,
                spawn_text_quads_for_new_entities,
                update_text_quads_on_change,
                cleanup_removed_text_displays,
            ),
        )
        .add_systems(
            PostUpdate,
            update_text_quad_transforms.after(TransformSystems::Propagate),
        );
}

// ===== SYSTEMS =====

fn handle_update_text_display_events(
    mut commands: Commands,
    mut events: MessageReader<UpdateEntityTextDisplay>,
) {
    for msg in events.read() {

        info!("UpdateEntityTextDisplay: entity={:?}, text={:?}", msg.entity, msg.text);

        match &msg.text {
            Some(t) => {
                commands
                    .entity(msg.entity)
                    .insert(EntityDisplayingText(t.clone()));
            }
            None => {
                info!("Removing EntityDisplayingText from entity {:?}", msg.entity);
                commands.entity(msg.entity).remove::<EntityDisplayingText>();
            }
        }
    }
}

fn update_text_quad_transforms(
    mut quads: Query<(&mut Transform, &GlobalTransform), With<TextQuad>>,
    cameras: Query<&GlobalTransform, With<Camera3d>>,
) {
    let Ok(cam_gt) = cameras.single() else { return };
    let cam_pos = cam_gt.translation();

    for (mut t, quad_gt) in &mut quads {
        let pos = quad_gt.translation();
        let to_cam = Vec3::new(cam_pos.x - pos.x, 0.0, cam_pos.z - pos.z);
        if to_cam.length_squared() > 1e-6 {
            let yaw = to_cam.z.atan2(to_cam.x);
            // Face -Z toward camera
            t.rotation = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2 - yaw);
        }
    }
}

fn spawn_text_quads_for_new_entities(
    mut commands: Commands,
    query: Query<(Entity, &EntityDisplayingText), Added<EntityDisplayingText>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut text_material_resource: ResMut<TextMaterialResource>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
) {
    for (entity, EntityDisplayingText(text)) in &query {
        spawn_text_quad(
            &mut commands,
            entity,
            text,
            &mut meshes,
            &mut text_material_resource,
            &mut materials,
            &mut color_mats,
            &mut images,
        );
    }
}

fn update_text_quads_on_change(
    mut commands: Commands,
    changed: Query<(Entity, &EntityDisplayingText, &Children), Changed<EntityDisplayingText>>,
    quads: Query<&TextQuad>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut text_material_resource: ResMut<TextMaterialResource>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    for (entity, EntityDisplayingText(text), children) in &changed {
        // Despawn existing text quad(s)
        for &child in children {
            if quads.get(child).is_ok() {
                commands.entity(child).despawn();
            }
        }
        spawn_text_quad(
            &mut commands,
            entity,
            text,
            &mut meshes,
            &mut text_material_resource,
            &mut materials,
            &mut color_mats,
            &mut images,
        );
    }
}

fn cleanup_removed_text_displays(
    mut commands: Commands,
    mut removed: RemovedComponents<EntityDisplayingText>,
    parents: Query<&Children>,
    quads: Query<&TextQuad>,
) {
    for entity in removed.read() {
        // If the entity still exists and has children, despawn any TextQuad children
        if let Ok(children) = parents.get(entity) {
            for &child in children {
                if quads.get(child).is_ok() {
                    commands.entity(child).despawn();
                }
            }
        }
    }
}

// ===== HELPERS =====

fn spawn_text_quad(
    commands: &mut Commands,
    parent: Entity,
    text: &str,
    meshes: &mut ResMut<Assets<Mesh>>,
    text_material_resource: &mut ResMut<TextMaterialResource>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    color_mats: &mut ResMut<Assets<ColorMaterial>>,
    images: &mut ResMut<Assets<Image>>,
) {
    // Get or create material from the resource
    let material =
        text_material_resource.get_or_create_material(text, commands, materials, images);

    let quad_mesh = meshes.add(Rectangle::new(6.0, 6.0));

    let quad = commands
        .spawn((
            Mesh3d(quad_mesh),
            MeshMaterial3d(material),
            Transform::from_translation(Vec3::new(0.0, 2.5, 0.0)),
            TextQuad,
        ))
        .id();

    commands.entity(parent).add_child(quad);
}
