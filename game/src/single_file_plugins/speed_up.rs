use crate::*;
use bevy::prelude::*;

pub fn speed_up_plugin(app: &mut App) {
    app
        // .add_systems(Update, disable_light_shadows)
        // .add_systems(Update, mark_meshes_no_shadows)
        // .add_systems(Update, force_unlit_materials)
        // .add_systems(Update, force_msaa_off_on_cameras)
        ;
}

// Shadows OFF for all present & future lights.
fn disable_light_shadows(
    mut d: Query<&mut DirectionalLight>,
    mut p: Query<&mut PointLight>,
    mut s: Query<&mut SpotLight>,
) {
    for mut l in d.iter_mut() {
        l.shadows_enabled = false;
    }
    for mut l in p.iter_mut() {
        l.shadows_enabled = false;
    }
    for mut l in s.iter_mut() {
        l.shadows_enabled = false;
    }
}

// Ensure no shadow passes run, even if something adds them later.
// Use an exclusive system to insert directly into the World.
// This avoids panicking if an entity is despawned by another system
// before queued Commands are applied.
fn mark_meshes_no_shadows(world: &mut World) {
    // Collect targets first to avoid mutable aliasing of `world`.
    let mut add_caster: Vec<Entity> = Vec::new();
    let mut add_receiver: Vec<Entity> = Vec::new();

    {
        let mut q = world.query_filtered::<Entity, (With<Mesh3d>, Without<NotShadowCaster>)>();
        for e in q.iter(world) {
            add_caster.push(e);
        }
    }

    {
        let mut q = world.query_filtered::<Entity, (With<Mesh3d>, Without<NotShadowReceiver>)>();
        for e in q.iter(world) {
            add_receiver.push(e);
        }
    }

    for e in add_caster {
        if let Ok(mut em) = world.get_entity_mut(e) {
            em.insert(NotShadowCaster);
        }
    }

    for e in add_receiver {
        if let Ok(mut em) = world.get_entity_mut(e) {
            em.insert(NotShadowReceiver);
        }
    }
}

// Keep materials “unlit” globally (handles hot-reload/new assets too).
fn force_unlit_materials(mut mats: ResMut<Assets<StandardMaterial>>) {
    for (_, m) in mats.iter_mut() {
        m.unlit = true;
    }
}

// MSAA OFF (0.15+: per-camera; 0.14: also insert resource Msaa::Off if you use it).
fn force_msaa_off_on_cameras(
    mut cams: Query<(&mut Camera, Option<&mut bevy::render::view::Msaa>)>,
) {
    use bevy::render::view::Msaa;
    for (mut _cam, msaa) in &mut cams {
        if let Some(mut msaa) = msaa {
            *msaa = Msaa::Off;
        }
    }
}
