use bevy::prelude::*;
use cocos_core::{
    BodyArea, Category, CocosDb, Exercise, ExerciseFilter, Routine, RoutineItem, SessionLog,
    TimerState, build_catalog_from_glb, discover_glb_animations, load_exercises_from_str,
};
use std::f32::consts::FRAC_PI_2;
use std::path::PathBuf;

const STARTER_EXERCISES_JSON: &str = include_str!("../../../assets/exercises/exercises.json");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppSection {
    Studio,
    Library,
    Routines,
    History,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraPreset {
    Auto,
    ThreeQuarter,
    Front,
    Side,
    Back,
}

#[derive(Debug, Clone, Copy)]
pub struct CameraPose {
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    pub target: Vec3,
}

/// Computes the optimal camera angle and target height for each movement type.
pub fn camera_pose_for_exercise(ex: &Exercise) -> CameraPose {
    let id = ex.id.to_ascii_lowercase();

    // Floor / mat / lying movements: lower target height and wider side-3/4 angle
    if id.contains("floor-")
        || id.contains("lying-")
        || id.contains("prone-")
        || id.contains("supine-")
        || id.contains("cat-cow")
        || id.contains("dead-bug")
        || id.contains("plank")
        || id.contains("cobra")
        || id.contains("sphinx")
        || id.contains("child-pose")
        || id.contains("bridge")
        || id.contains("bird-dog")
        || id.contains("open-book")
        || id.contains("happy-baby")
        || id.contains("pigeon")
        || id.contains("thread-the-needle")
        || id.contains("downward-dog")
    {
        return CameraPose {
            yaw: 0.92,
            pitch: 0.34,
            distance: 2.55,
            target: Vec3::new(0.0, 0.38, 0.0),
        };
    }

    // Seated / chair movements: mid-low target height
    if id.contains("chair-")
        || id.contains("seated-")
        || id.contains("butterfly")
        || id.contains("staff-pose")
    {
        return CameraPose {
            yaw: 0.52,
            pitch: 0.22,
            distance: 2.65,
            target: Vec3::new(0.0, 0.65, 0.0),
        };
    }

    // Neck & upper-body movements: closer upper-torso framing
    if matches!(ex.body_area, BodyArea::Neck | BodyArea::Shoulders)
        || id.contains("neck")
        || id.contains("chin-tuck")
        || id.contains("trap")
        || id.contains("levator")
        || id.contains("shoulder")
        || id.contains("scapular")
        || id.contains("wrist")
    {
        return CameraPose {
            yaw: 0.30,
            pitch: 0.14,
            distance: 2.15,
            target: Vec3::new(0.0, 1.24, 0.0),
        };
    }

    // Lower-body / squats / lunges: full-body side-three-quarter angle
    if matches!(ex.body_area, BodyArea::Legs | BodyArea::Hips) {
        return CameraPose {
            yaw: 0.72,
            pitch: 0.18,
            distance: 3.05,
            target: Vec3::new(0.0, 0.85, 0.0),
        };
    }

    // Default full-body 3/4 view
    CameraPose {
        yaw: 0.45,
        pitch: 0.22,
        distance: 2.95,
        target: Vec3::new(0.0, 0.90, 0.0),
    }
}

pub fn camera_pose_for_preset(preset: CameraPreset, ex: Option<&Exercise>) -> CameraPose {
    let base = ex.map(camera_pose_for_exercise).unwrap_or(CameraPose {
        yaw: 0.45,
        pitch: 0.22,
        distance: 2.95,
        target: Vec3::new(0.0, 0.90, 0.0),
    });

    match preset {
        CameraPreset::Auto => base,
        CameraPreset::ThreeQuarter => CameraPose {
            yaw: 0.45,
            pitch: 0.22,
            ..base
        },
        CameraPreset::Front => CameraPose {
            yaw: 0.0,
            pitch: 0.14,
            ..base
        },
        CameraPreset::Side => CameraPose {
            yaw: FRAC_PI_2,
            pitch: 0.14,
            ..base
        },
        CameraPreset::Back => CameraPose {
            yaw: std::f32::consts::PI,
            pitch: 0.14,
            ..base
        },
    }
}

/// Central application state shared between the Bevy 3D scene and `egui` panels.
#[derive(Resource)]
pub struct AppState {
    pub db: CocosDb,
    pub section: AppSection,
    pub theme: ThemeMode,
    pub theme_dirty: bool,
    pub total_count: usize,
    pub exercises: Vec<Exercise>,
    pub routines: Vec<Routine>,
    pub recent_logs: Vec<SessionLog>,
    pub new_routine_name: String,
    pub new_routine_desc: String,
    pub draft_routine_items: Vec<RoutineItem>,
    pub search_query: String,
    pub filter_category: Option<Category>,
    pub filter_body_area: Option<BodyArea>,
    pub selected: Option<Exercise>,
    pub selection_dirty: bool,
    pub playback_paused: bool,
    pub playback_speed: f32,
    pub mannequin_locked: bool,
    pub active_preset: CameraPreset,
    pub target_camera_pose: CameraPose,
    pub timer: TimerState,
    pub status_note: String,
}

impl AppState {
    pub fn initialize() -> Self {
        let db_path = resolve_db_path();
        if let Some(parent) = db_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }

        let mut db = CocosDb::open(&db_path)
            .unwrap_or_else(|_| CocosDb::open_in_memory().expect("fallback in-memory db"));

        let starter = load_exercises_from_str(STARTER_EXERCISES_JSON).unwrap_or_default();
        let catalog = match std::fs::read(resolve_asset_path("assets/models/exercises.glb")) {
            Ok(bytes) => match discover_glb_animations(&bytes) {
                Ok(clips) => build_catalog_from_glb(&starter, &clips, "models/exercises.glb"),
                Err(_) => starter,
            },
            Err(_) => starter,
        };

        let _ = db.upsert_exercises(&catalog);
        seed_default_routines(&mut db);

        let exercises = db
            .search_exercises(&ExerciseFilter::default())
            .unwrap_or_else(|_| catalog.clone());
        let routines = db.list_routines().unwrap_or_default();
        let recent_logs = db.recent_logs(50).unwrap_or_default();

        let selected = exercises.first().cloned();
        let target_camera_pose = camera_pose_for_preset(CameraPreset::Auto, selected.as_ref());
        let timer = selected
            .as_ref()
            .map(|e| TimerState::new(1, e.default_reps, e.tempo, 15))
            .unwrap_or_else(|| TimerState::new(1, 10, Default::default(), 15));

        Self {
            db,
            section: AppSection::Studio,
            theme: ThemeMode::Light,
            theme_dirty: true,
            total_count: catalog.len(),
            exercises,
            routines,
            recent_logs,
            new_routine_name: String::new(),
            new_routine_desc: String::new(),
            draft_routine_items: Vec::new(),
            search_query: String::new(),
            filter_category: None,
            filter_body_area: None,
            selected,
            selection_dirty: true,
            playback_paused: false,
            playback_speed: 1.0,
            mannequin_locked: true,
            active_preset: CameraPreset::Auto,
            target_camera_pose,
            timer,
            status_note: format!("{} movements ready offline", catalog.len()),
        }
    }

    pub fn refresh_search(&mut self) {
        let filter = ExerciseFilter {
            query: if self.search_query.trim().is_empty() {
                None
            } else {
                Some(self.search_query.clone())
            },
            category: self.filter_category,
            body_area: self.filter_body_area,
        };
        if let Ok(results) = self.db.search_exercises(&filter) {
            self.exercises = results;
        }
    }

    pub fn refresh_history(&mut self) {
        if let Ok(logs) = self.db.recent_logs(50) {
            self.recent_logs = logs;
        }
    }

    pub fn refresh_routines(&mut self) {
        if let Ok(routines) = self.db.list_routines() {
            self.routines = routines;
        }
    }

    pub fn select_exercise(&mut self, exercise: Exercise) {
        self.timer = TimerState::new(1, exercise.default_reps, exercise.tempo, 15);
        self.active_preset = CameraPreset::Auto;
        self.target_camera_pose = camera_pose_for_exercise(&exercise);
        self.selected = Some(exercise);
        self.selection_dirty = true;
        self.playback_paused = false;
    }

    pub fn set_camera_preset(&mut self, preset: CameraPreset) {
        self.active_preset = preset;
        self.target_camera_pose = camera_pose_for_preset(preset, self.selected.as_ref());
    }
}

fn seed_default_routines(db: &mut CocosDb) {
    if db.list_routines().map(|r| r.is_empty()).unwrap_or(false) {
        let desk_reset = Routine {
            id: "desk-reset".to_string(),
            name: "5-Min Desk Reset".to_string(),
            description: "Relieve neck, thoracic spine, and tight hip flexors after sitting."
                .to_string(),
            items: vec![
                RoutineItem {
                    exercise_id: "neck-side-tilt".to_string(),
                    order_index: 0,
                    sets: 1,
                    target_value: 2,
                    rest_seconds: 10,
                },
                RoutineItem {
                    exercise_id: "thoracic-open-book".to_string(),
                    order_index: 1,
                    sets: 1,
                    target_value: 8,
                    rest_seconds: 10,
                },
                RoutineItem {
                    exercise_id: "hip-flexor-half-kneel".to_string(),
                    order_index: 2,
                    sets: 1,
                    target_value: 2,
                    rest_seconds: 10,
                },
            ],
        };
        let _ = db.save_routine(&desk_reset);
    }
}

fn resolve_db_path() -> PathBuf {
    if let Some(appdata) = std::env::var_os("APPDATA") {
        PathBuf::from(appdata).join("Cocos").join("cocos.db")
    } else {
        PathBuf::from("cocos.db")
    }
}

pub fn resolve_asset_path(relative: &str) -> PathBuf {
    if let Ok(cwd) = std::env::current_dir() {
        let from_cwd = cwd.join(relative);
        if from_cwd.exists() {
            return from_cwd;
        }
    }
    let from_manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(relative);
    if from_manifest.exists() {
        return from_manifest;
    }
    PathBuf::from(relative)
}
