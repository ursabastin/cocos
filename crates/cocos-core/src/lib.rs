#![forbid(unsafe_code)]

pub mod catalog;
pub mod db;
pub mod error;
pub mod models;
pub mod timer;

pub use catalog::{build_catalog_from_glb, discover_glb_animations};
pub use db::CocosDb;
pub use error::{CocosError, Result};
pub use models::{
    BodyArea, Category, Exercise, ExerciseFilter, Routine, RoutineItem, SessionLog, Tempo,
    load_exercises_from_str,
};
pub use timer::{TimerPhase, TimerState, TimerTick};
