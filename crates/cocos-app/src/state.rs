use bevy::prelude::*;
use cocos_core::{
    BodyArea, Category, CocosDb, Exercise, ExerciseFilter, TimerState, build_catalog_from_glb,
    discover_glb_animations, load_exercises_from_str,
};
use std::path::PathBuf;

const STARTER_EXERCISES_JSON: &str = include_str!("../../../assets/exercises/exercises.json");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraPreset {
    ThreeQuarter,
    Front,
    Side,
    Back,
}

/// Central application state shared between the Bevy 3D scene and `egui` panels.
#[derive(Resource)]
pub struct AppState {
    pub db: CocosDb,
    pub total_count: usize,
    pub exercises: Vec<Exercise>,
    pub search_query: String,
    pub filter_category: Option<Category>,
    pub filter_body_area: Option<BodyArea>,
    pub selected: Option<Exercise>,
    pub selection_dirty: bool,
    pub playback_paused: bool,
    pub playback_speed: f32,
    pub camera_preset: Option<CameraPreset>,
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
        let exercises = db
            .search_exercises(&ExerciseFilter::default())
            .unwrap_or_else(|_| catalog.clone());

        let selected = exercises.first().cloned();
        let timer = selected
            .as_ref()
            .map(|e| TimerState::new(1, e.default_reps, e.tempo, 15))
            .unwrap_or_else(|| TimerState::new(1, 10, Default::default(), 15));

        Self {
            db,
            total_count: catalog.len(),
            exercises,
            search_query: String::new(),
            filter_category: None,
            filter_body_area: None,
            selected,
            selection_dirty: true,
            playback_paused: false,
            playback_speed: 1.0,
            camera_preset: Some(CameraPreset::ThreeQuarter),
            timer,
            status_note: format!("Loaded {} movements locally", catalog.len()),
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

    pub fn select_exercise(&mut self, exercise: Exercise) {
        self.timer = TimerState::new(1, exercise.default_reps, exercise.tempo, 15);
        self.selected = Some(exercise);
        self.selection_dirty = true;
        self.playback_paused = false;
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
    let direct = PathBuf::from(relative);
    if direct.exists() {
        return direct;
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(relative)
}
