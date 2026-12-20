use crate::state::{AppSection, AppState, ThemeMode};
use bevy::gltf::Gltf;
use bevy::input::mouse::{MouseMotion, MouseWheel};
use bevy::prelude::*;
use bevy_egui::EguiContexts;
use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;

pub struct ScenePlugin;

impl Plugin for ScenePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::srgb_u8(247, 247, 248)))
            .init_resource::<OrbitCamera>()
            .init_resource::<AnimationLibrary>()
            .add_systems(Startup, setup_studio_scene)
            .add_systems(
                Update,
                (
                    sync_theme_and_visibility,
                    build_animation_graph_on_load,
                    sync_selected_animation,
                    update_orbit_camera,
                    tick_session_timer,
                ),
            );
    }
}

#[derive(Component)]
struct StudioFloor;

#[derive(Component)]
struct MannequinRoot;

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
            pitch: 0.22,
            distance: 2.95,
            target: Vec3::new(0.0, 0.90, 0.0),
        }
    }
}

fn setup_studio_scene(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let gltf_handle: Handle<Gltf> = asset_server.load("models/exercises.glb");
    commands.insert_resource(MannequinAsset(gltf_handle));
    commands.spawn((
        MannequinRoot,
        WorldAssetRoot(
            asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/exercises.glb")),
        ),
    ));

    // Studio floor disc
    commands.spawn((
        StudioFloor,
        Mesh3d(meshes.add(Circle::new(1.55))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb_u8(234, 236, 239),
            perceptual_roughness: 0.9,
            metallic: 0.01,
            ..default()
        })),
        Transform::from_rotation(Quat::from_rotation_x(-FRAC_PI_2)),
    ));

    // Key light
    commands.spawn((
        DirectionalLight {
            illuminance: 12_000.0,
            ..default()
        },
        Transform::from_xyz(3.0, 5.5, 4.0).looking_at(Vec3::new(0.0, 0.9, 0.0), Vec3::Y),
    ));

    // Soft teal rim light
    commands.spawn((
        PointLight {
            color: Color::srgb_u8(20, 184, 166),
            intensity: 35_000.0,
            range: 12.0,
            ..default()
        },
        Transform::from_xyz(-2.5, 2.2, -2.5),
    ));

    // Neutral fill light
    commands.spawn((
        PointLight {
            color: Color::srgb_u8(248, 250, 252),
            intensity: 30_000.0,
            range: 12.0,
            ..default()
        },
        Transform::from_xyz(2.5, 1.8, -2.0),
    ));

    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(1.3, 1.6, 2.8).looking_at(Vec3::new(0.0, 0.9, 0.0), Vec3::Y),
    ));
}

#[allow(clippy::type_complexity)]
fn sync_theme_and_visibility(
    state: Res<AppState>,
    mut clear_color: ResMut<ClearColor>,
    floor_query: Query<&MeshMaterial3d<StandardMaterial>, With<StudioFloor>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut vis_query: Query<&mut Visibility, Or<(With<MannequinRoot>, With<StudioFloor>)>>,
) {
    let show_stage = state.section == AppSection::Studio;
    for mut vis in &mut vis_query {
        *vis = if show_stage {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }

    if state.is_changed() {
        let (bg, floor_col) = match state.theme {
            ThemeMode::Light => (Color::srgb_u8(247, 247, 248), Color::srgb_u8(234, 236, 239)),
            ThemeMode::Dark => (Color::srgb_u8(17, 18, 21), Color::srgb_u8(27, 29, 34)),
        };
        clear_color.0 = bg;
        for mat_handle in &floor_query {
            if let Some(mut mat) = materials.get_mut(&mat_handle.0) {
                mat.base_color = floor_col;
            }
        }
    }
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

#[allow(clippy::too_many_arguments)]
fn update_orbit_camera(
    time: Res<Time>,
    mut state: ResMut<AppState>,
    mut orbit: ResMut<OrbitCamera>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mut mouse_motion: MessageReader<MouseMotion>,
    mut mouse_wheel: MessageReader<MouseWheel>,
    mut egui_ctx: EguiContexts,
    mut cameras: Query<&mut Transform, With<Camera3d>>,
) {
    let pointer_over_ui = egui_ctx
        .ctx_mut()
        .map(|ctx| ctx.is_pointer_over_egui() || ctx.egui_wants_pointer_input())
        .unwrap_or(false);

    let mut user_orbiting = false;
    if !state.mannequin_locked && state.section == AppSection::Studio && !pointer_over_ui {
        if mouse_buttons.pressed(MouseButton::Left) || mouse_buttons.pressed(MouseButton::Right) {
            for ev in mouse_motion.read() {
                orbit.yaw -= ev.delta.x * 0.008;
                orbit.pitch = (orbit.pitch + ev.delta.y * 0.008).clamp(-0.35, 1.25);
                user_orbiting = true;
            }
        } else {
            mouse_motion.clear();
        }

        for ev in mouse_wheel.read() {
            orbit.distance = (orbit.distance - ev.y * 0.25).clamp(1.4, 6.5);
            user_orbiting = true;
        }
    } else {
        mouse_motion.clear();
        mouse_wheel.clear();
    }

    if user_orbiting {
        state.target_camera_pose.yaw = orbit.yaw;
        state.target_camera_pose.pitch = orbit.pitch;
        state.target_camera_pose.distance = orbit.distance;
    } else {
        // Smoothly frame the mannequin to the active exercise's optimal angle & position
        let t = (time.delta_secs() * 8.0).clamp(0.0, 1.0);
        orbit.yaw = orbit.yaw + (state.target_camera_pose.yaw - orbit.yaw) * t;
        orbit.pitch = orbit.pitch + (state.target_camera_pose.pitch - orbit.pitch) * t;
        orbit.distance = orbit.distance + (state.target_camera_pose.distance - orbit.distance) * t;
        orbit.target = orbit.target.lerp(state.target_camera_pose.target, t);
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
        state.refresh_history();
        state.status_note = format!("Logged completed session: {}", ex.name);
    }
}
