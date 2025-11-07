use crate::utils::Spline;
use crate::*;
use bevy::prelude::*;

const START_DOTS_AT: f32 = 0.7; // expected in [0.0, 1.0]

const START_OFFSET_ABOVE: f32 = 12.0;

const UNIT_LENGTH_PER_JIGGLE: f32 = 6.0;

#[derive(Resource, Debug)]
pub struct SendStingersSettings {
    pub active: bool,
    pub stinger_origin: Vec3,
    pub cooldown: f32,
    pub last_sent: f32,
    pub stinger_speed: f32,
    pub stinger_speed_when_close: f32,
}

impl Default for SendStingersSettings {
    fn default() -> Self {
        Self {
            active: false,
            stinger_origin: Vec3::ZERO,
            cooldown: 0.5,
            last_sent: f32::NEG_INFINITY,
            stinger_speed: 20.0,
            stinger_speed_when_close: 6.0,
        }
    }
}

#[derive(Component, Debug)]
struct Stinger {
    path: Option<Spline>,
    target: Entity,
    current_t: f32,
    speed: f32,
    stinger_appearance: Option<Entity>,
    dot_appearances: Vec<Entity>,
}

impl Stinger {
    fn ensure_path(
        &mut self,
        settings: &SendStingersSettings,
        target: &Transform,
        rng: &mut Random,
    ) {
        if self.path.is_none() {
            let target_pos = target.translation + Vec3::Y * START_OFFSET_ABOVE;
            self.rebuild_path(settings.stinger_origin, target_pos, 1.0, rng);
        }
    }

    fn rebuild_path(&mut self, start: Vec3, end: Vec3, jitter: f32, rng: &mut Random) {
        self.path = Some(build_stinger_path(start, end, rng, jitter, None));
        self.current_t = 0.0;
    }

    fn path_length(&self) -> f32 {
        self.path.as_ref().map_or(1.0, |path| path.total_length())
    }

    fn pose(&self) -> Option<(Vec3, Quat)> {
        self.path
            .as_ref()
            .map(|path| path_pose(path, self.current_t))
    }
}

#[derive(Component, Default)]
struct StingerAppearance;

#[derive(Component, Debug, Clone, Copy)]
struct StingerDot;

#[derive(Resource, Debug, Clone)]
struct StingerAssets {
    stinger_mesh: Handle<Mesh>,
    stinger_material: Handle<StandardMaterial>,
    dot_mesh: Handle<Mesh>,
    dot_material: Handle<StandardMaterial>,
}

fn setup_stinger_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let stinger_mesh = meshes.add(Cone {
        radius: 0.15,
        height: 0.5,
    });
    let stinger_material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.1, 0.0, 0.0, 1.0),
        unlit: true,
        ..default()
    });

    let dot_mesh = meshes.add(Cylinder {
        radius: 0.03,
        half_height: 0.1,
    });
    let dot_material = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.1, 0.1, 1.0),
        unlit: true,
        ..default()
    });

    commands.insert_resource(StingerAssets {
        stinger_mesh,
        stinger_material,
        dot_mesh,
        dot_material,
    });
}

pub fn stingers_plugin(app: &mut App) {
    app.insert_resource(SendStingersSettings::default())
        .add_systems(Startup, setup_stinger_assets)
        .add_systems(Update, (spawn_stinger_system, update_stinger_system));
}

#[derive(Event, Debug, Clone, Copy)]
pub struct SendStingerToTarget(Entity);

// Spawn a stinger following a jittered spline from above the player
fn spawn_stinger_system(
    mut commands: Commands,
    mut send: ResMut<SendStingersSettings>,
    time: Res<Time>,
    player_q: Query<Entity, With<PlayerControlled>>,
    stinger_assets: Res<StingerAssets>,
) {
    if !send.active {
        return;
    }

    let now = time.elapsed_secs();
    if now - send.last_sent < send.cooldown {
        return;
    }

    let Ok(player) = player_q.single() else {
        return;
    };

    // spawn stinger cone appearance as an independent entity (no parenting)
    let appearance_entity = commands
        .spawn((
            StingerAppearance,
            Mesh3d(stinger_assets.stinger_mesh.clone()),
            MeshMaterial3d(stinger_assets.stinger_material.clone()),
            Transform::default(),
            NotShadowCaster,
            NotShadowReceiver,
        ))
        .id();

    // spawn stinger, referencing the appearance entity directly
    let _stinger_entity = commands
        .spawn((
            // Path is built lazily in update to remove duplication
            Stinger {
                path: None,
                target: player,
                current_t: 0.0,
                speed: send.stinger_speed,
                stinger_appearance: Some(appearance_entity),
                dot_appearances: vec![],
            },
        ))
        .id();

    send.last_sent = now;
}

fn update_stinger_system(
    mut commands: Commands,

    time: Res<Time>,

    send: Res<SendStingersSettings>,

    mut stinger_query: Query<(Entity, &mut Stinger)>,
    mut stinger_appearance_query: Query<
        &mut Transform,
        (With<StingerAppearance>, Without<Stinger>),
    >,
    mut target_entity_query: Query<&Transform, (Without<Stinger>, Without<StingerAppearance>)>,
    stinger_assets: Res<StingerAssets>,
    mut rng: ResMut<Random>,
) {
    let dt = time.delta_secs();

    for (entity, mut stinger) in stinger_query.iter_mut() {
        let Ok(target_transform) = target_entity_query.get(stinger.target) else {
            continue;
        };

        stinger.ensure_path(&send, target_transform, rng.as_mut());
        stinger.current_t += (stinger.speed * dt) / stinger.path_length();

        let Some((pos, rot)) = stinger.pose() else {
            continue;
        };

        if let Some(appearance_entity) = stinger.stinger_appearance {
            if let Ok(mut transform) = stinger_appearance_query.get_mut(appearance_entity) {
                transform.translation = pos;
                transform.rotation = rot;
            }

            if stinger.dot_appearances.is_empty() {
                let close_enough_to_spawn_dots = pos.distance(target_transform.translation) < 20.0;
                let should_retarget = stinger.current_t > 0.5 || close_enough_to_spawn_dots;

                if should_retarget {
                    let target_pos = if close_enough_to_spawn_dots {
                        target_transform.translation
                    } else {
                        target_transform.translation + Vec3::Y * START_OFFSET_ABOVE
                    };
                    let jitter = if close_enough_to_spawn_dots { 2.0 } else { 1.0 };

                    stinger.rebuild_path(pos, target_pos, jitter, rng.as_mut());

                    if close_enough_to_spawn_dots {
                        stinger.speed = send.stinger_speed_when_close;
                        if let Some(path) = stinger.path.as_ref() {
                            stinger.dot_appearances =
                                spawn_stinger_dots(&mut commands, &stinger_assets, path);
                        }
                    }
                }
            }
        }

        if stinger.current_t >= 1.0 {
            despawn_stinger(&mut commands, entity, &mut stinger);
        }
    }
}

fn spawn_stinger_dots(
    commands: &mut Commands,
    assets: &StingerAssets,
    path: &Spline,
) -> Vec<Entity> {
    let num_dots = 15;
    let start = START_DOTS_AT.clamp(0.0, 1.0);
    let mut samples = Vec::with_capacity(num_dots);
    for i in 0..num_dots {
        let alpha = if num_dots > 1 {
            i as f32 / (num_dots as f32 - 1.0)
        } else {
            0.0
        };
        let t = start + alpha * (1.0 - start);
        samples.push(path_pose(path, t));
    }

    samples
        .into_iter()
        .map(|(dot_pos, dot_rot)| {
            commands
                .spawn((
                    StingerDot,
                    Mesh3d(assets.dot_mesh.clone()),
                    MeshMaterial3d(assets.dot_material.clone()),
                    Transform {
                        translation: dot_pos,
                        rotation: dot_rot,
                        ..Default::default()
                    },
                    NotShadowCaster,
                    NotShadowReceiver,
                ))
                .id()
        })
        .collect()
}

fn despawn_stinger(commands: &mut Commands, entity: Entity, stinger: &mut Stinger) {
    if let Some(appearance_entity) = stinger.stinger_appearance.take() {
        commands.entity(appearance_entity).despawn();
    }
    for dot in stinger.dot_appearances.drain(..) {
        commands.entity(dot).despawn();
    }
    commands.entity(entity).despawn();
}

// World-space pose at path parameter t (+Y faces along tangent)
fn path_pose(path: &Spline, t: f32) -> (Vec3, Quat) {
    let t = t.clamp(0.0, 1.0);
    let pos = path.sample_even_distance_at(t);
    // Peek slightly ahead for tangent; fallback to +Y if degenerate
    let ahead_t = (t + 0.01).min(1.0);
    let next = path.sample_even_distance_at(ahead_t);
    let forward = (next - pos).try_normalize().unwrap_or(Vec3::Y);
    (pos, Quat::from_rotation_arc(Vec3::Y, forward))
}

fn build_stinger_path(
    start: Vec3,
    end: Vec3,
    rng: &mut Random,
    path_jitter: f32,
    steps_override: Option<usize>,
) -> Spline {
    // Derive a reasonable step count from distance, but allow override
    let distance = start.distance(end);
    let derived_steps = (distance / UNIT_LENGTH_PER_JIGGLE).ceil().max(2.0) as usize;
    let num_path_steps = steps_override.unwrap_or(derived_steps);
    let step = 1.0 / num_path_steps as f32;
    let jitter = -path_jitter..path_jitter;
    Spline::new_catmull_rom(
        std::iter::once(start)
            .chain((1..num_path_steps).map(|i| {
                let t = i as f32 * step;
                start
                    + (end - start) * t
                    + Vec3::new(
                        rng.random_range(jitter.clone()),
                        rng.random_range(jitter.clone()),
                        rng.random_range(jitter.clone()),
                    )
            }))
            .chain(std::iter::once(end))
            .chain(std::iter::once(end - Vec3::Y))
            .chain(std::iter::once(end - Vec3::Y * 2.0))
            .collect(),
    )
}
