use crate::state::{AppState, CameraPreset};
use bevy::gltf::Gltf;
use bevy::input::mouse::{MouseMotion, MouseWheel};
use bevy::prelude::*;
use bevy_egui::EguiContexts;
use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;

pub struct ScenePlugin;

impl Plugin for ScenePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::srgb_u8(14, 17, 22)))
            .init_resource::<OrbitCamera>()
            .init_resource::<AnimationLibrary>()
            .add_systems(Startup, setup_studio_scene)
            .add_systems(
                Update,
                (
                    build_animation_graph_on_load,
                    sync_selected_animation,
                    update_orbit_camera,
                    tick_session_timer,
                ),
            );
    }
}

#[derive(Resource)]
struct MannequinAsset(Handle<Gltf>);

#[derive(Resource, Default)]
struct AnimationLibrary {
    graph_built: bool,
    graph: Handle<AnimationGraph>,
    nodes: HashMap<String, AnimationNodeIndex>,
    active_clip: Option<String>,
}

#[derive(Resource)]
struct OrbitCamera {
    yaw: f32,
    pitch: f32,
    distance: f32,
    target: Vec3,
}

impl Default for OrbitCamera {
    fn default() -> Self {
        Self {
            yaw: 0.45,
            pitch: 0.25,
            distance: 3.1,
            target: Vec3::new(0.0, 0.9, 0.0),
        }
    }
}

fn setup_studio_scene(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Load the MIT-licensed exercises.glb mannequin + 435 animations
    let gltf_handle: Handle<Gltf> = asset_server.load("models/exercises.glb");
    commands.insert_resource(MannequinAsset(gltf_handle));
    commands.spawn(WorldAssetRoot(
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/exercises.glb")),
    ));

    // Studio floor disc
    commands.spawn((
        Mesh3d(meshes.add(Circle::new(1.6))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb_u8(22, 27, 34),
            perceptual_roughness: 0.85,
            metallic: 0.05,
            ..default()
        })),
        Transform::from_rotation(Quat::from_rotation_x(-FRAC_PI_2)),
    ));

    // Key light (cool neutral)
    commands.spawn((
        DirectionalLight {
            illuminance: 10_000.0,
            ..default()
        },
        Transform::from_xyz(3.0, 5.0, 4.0).looking_at(Vec3::new(0.0, 0.9, 0.0), Vec3::Y),
    ));

    // Subtle teal rim light
    commands.spawn((
        PointLight {
            color: Color::srgb_u8(45, 212, 191),
            intensity: 40_000.0,
            range: 12.0,
            ..default()
        },
        Transform::from_xyz(-2.5, 2.2, -2.5),
    ));

    // Warm fill light
    commands.spawn((
        PointLight {
            color: Color::srgb_u8(240, 244, 248),
            intensity: 25_000.0,
            range: 12.0,
            ..default()
        },
        Transform::from_xyz(2.5, 1.8, -2.0),
    ));

    // Orbit camera
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(1.3, 1.6, 2.8).looking_at(Vec3::new(0.0, 0.9, 0.0), Vec3::Y),
    ));
}

fn build_animation_graph_on_load(
    gltf_res: Option<Res<MannequinAsset>>,
    gltfs: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut lib: ResMut<AnimationLibrary>,
) {
    if lib.graph_built {
        return;
    }
    let Some(gltf_res) = gltf_res else {
        return;
    };
    let Some(gltf) = gltfs.get(&gltf_res.0) else {
        return;
    };

    let mut graph = AnimationGraph::new();
    let mut nodes = HashMap::new();
    for (name, clip_handle) in &gltf.named_animations {
        let node = graph.add_clip(clip_handle.clone(), 1.0, graph.root);
        nodes.insert(name.to_string(), node);
    }

    lib.graph = graphs.add(graph);
    lib.nodes = nodes;
    lib.graph_built = true;
}

fn sync_selected_animation(
    mut commands: Commands,
    mut state: ResMut<AppState>,
    mut lib: ResMut<AnimationLibrary>,
    mut players: Query<(Entity, &mut AnimationPlayer)>,
) {
    if !lib.graph_built {
        return;
    }

    let Some(selected) = state.selected.as_ref() else {
        return;
    };
    let clip_name = selected.anim_clip.clone();
    let need_switch = state.selection_dirty || lib.active_clip.as_deref() != Some(&clip_name);

    for (entity, mut player) in &mut players {
        if need_switch && let Some(&node_idx) = lib.nodes.get(&clip_name) {
            commands
                .entity(entity)
                .insert(AnimationGraphHandle(lib.graph.clone()));
            player.stop_all();
            player.play(node_idx).repeat();
            lib.active_clip = Some(clip_name.clone());
            state.selection_dirty = false;
        }

        if let Some(&node_idx) = lib.nodes.get(&clip_name)
            && let Some(active) = player.animation_mut(node_idx)
        {
            if state.playback_paused {
                active.pause();
            } else {
                active.resume();
            }
            active.set_speed(state.playback_speed);
        }
    }
}

fn update_orbit_camera(
    mut state: ResMut<AppState>,
    mut orbit: ResMut<OrbitCamera>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mut mouse_motion: MessageReader<MouseMotion>,
    mut mouse_wheel: MessageReader<MouseWheel>,
    mut egui_ctx: EguiContexts,
    mut cameras: Query<&mut Transform, With<Camera3d>>,
) {
    if let Some(preset) = state.camera_preset.take() {
        match preset {
            CameraPreset::ThreeQuarter => {
                orbit.yaw = 0.45;
                orbit.pitch = 0.25;
                orbit.distance = 3.1;
            }
            CameraPreset::Front => {
                orbit.yaw = 0.0;
                orbit.pitch = 0.15;
                orbit.distance = 3.0;
            }
            CameraPreset::Side => {
                orbit.yaw = FRAC_PI_2;
                orbit.pitch = 0.15;
                orbit.distance = 3.0;
            }
            CameraPreset::Back => {
                orbit.yaw = std::f32::consts::PI;
                orbit.pitch = 0.15;
                orbit.distance = 3.0;
            }
        }
    }

    let pointer_over_ui = egui_ctx
        .ctx_mut()
        .map(|ctx| ctx.is_pointer_over_egui() || ctx.egui_wants_pointer_input())
        .unwrap_or(false);

    if !pointer_over_ui {
        if mouse_buttons.pressed(MouseButton::Left) || mouse_buttons.pressed(MouseButton::Right) {
            for ev in mouse_motion.read() {
                orbit.yaw -= ev.delta.x * 0.008;
                orbit.pitch = (orbit.pitch + ev.delta.y * 0.008).clamp(-0.35, 1.25);
            }
        } else {
            mouse_motion.clear();
        }

        for ev in mouse_wheel.read() {
            orbit.distance = (orbit.distance - ev.y * 0.25).clamp(1.4, 6.5);
        }
    } else {
        mouse_motion.clear();
        mouse_wheel.clear();
    }

    let offset = Vec3::new(
        orbit.distance * orbit.pitch.cos() * orbit.yaw.sin(),
        orbit.distance * orbit.pitch.sin(),
        orbit.distance * orbit.pitch.cos() * orbit.yaw.cos(),
    );
    for mut transform in &mut cameras {
        transform.translation = orbit.target + offset;
        transform.look_at(orbit.target, Vec3::Y);
    }
}

fn tick_session_timer(time: Res<Time>, mut state: ResMut<AppState>) {
    let tick = state.timer.tick(time.delta_secs());
    if tick.session_completed
        && let Some(ex) = state.selected.clone()
    {
        let duration = u32::from(ex.default_reps)
            * u32::from(ex.tempo.eccentric_secs + ex.tempo.hold_secs + ex.tempo.concentric_secs);
        let _ = state.db.log_session(None, &ex.id, duration.max(10));
        state.status_note = format!("Logged completed session: {}", ex.name);
    }
}
