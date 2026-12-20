use crate::error::Result;
use serde::{Deserialize, Serialize};

/// Movement category for filtering and session pacing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Stretch,
    Mobility,
    Strength,
}

impl Category {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Stretch => "stretch",
            Self::Mobility => "mobility",
            Self::Strength => "strength",
        }
    }

    pub fn from_db(s: &str) -> Option<Self> {
        match s {
            "stretch" => Some(Self::Stretch),
            "mobility" => Some(Self::Mobility),
            "strength" => Some(Self::Strength),
            _ => None,
        }
    }
}

/// Primary body region targeted by a movement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BodyArea {
    Neck,
    Shoulders,
    Back,
    Hips,
    Legs,
    Core,
    FullBody,
}

impl BodyArea {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Neck => "neck",
            Self::Shoulders => "shoulders",
            Self::Back => "back",
            Self::Hips => "hips",
            Self::Legs => "legs",
            Self::Core => "core",
            Self::FullBody => "full_body",
        }
    }

    pub fn from_db(s: &str) -> Option<Self> {
        match s {
            "neck" => Some(Self::Neck),
            "shoulders" => Some(Self::Shoulders),
            "back" => Some(Self::Back),
            "hips" => Some(Self::Hips),
            "legs" => Some(Self::Legs),
            "core" => Some(Self::Core),
            "full_body" => Some(Self::FullBody),
            _ => None,
        }
    }
}

/// Tempo in seconds for eccentric, isometric hold, and concentric phases.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tempo {
    pub eccentric_secs: u16,
    pub hold_secs: u16,
    pub concentric_secs: u16,
}

impl Default for Tempo {
    fn default() -> Self {
        Self {
            eccentric_secs: 3,
            hold_secs: 2,
            concentric_secs: 2,
        }
    }
}

/// A single exercise, stretch, or mobility drill with 3D model metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Exercise {
    pub id: String,
    pub name: String,
    pub category: Category,
    pub body_area: BodyArea,
    pub primary_muscles: Vec<String>,
    pub secondary_muscles: Vec<String>,
    pub glb_path: String,
    pub anim_clip: String,
    pub default_hold_secs: u16,
    pub default_reps: u16,
    pub tempo: Tempo,
    pub cues: Vec<String>,
    pub common_mistakes: Vec<String>,
}

/// Filter criteria for querying the local exercise catalog.
#[derive(Debug, Default, Clone)]
pub struct ExerciseFilter {
    pub query: Option<String>,
    pub category: Option<Category>,
    pub body_area: Option<BodyArea>,
}

/// A saved workout or stretching routine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Routine {
    pub id: String,
    pub name: String,
    pub description: String,
    pub items: Vec<RoutineItem>,
}

/// One step inside a routine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoutineItem {
    pub exercise_id: String,
    pub order_index: u32,
    pub sets: u16,
    /// Reps for strength/mobility, or hold seconds for static stretches.
    pub target_value: u16,
    pub rest_seconds: u16,
}

/// A completed exercise or routine log entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionLog {
    pub id: i64,
    pub routine_id: Option<String>,
    pub exercise_id: String,
    pub completed_at: String,
    pub duration_seconds: u32,
}

/// Parses an `exercises.json` payload into a validated list of exercises.
pub fn load_exercises_from_str(json: &str) -> Result<Vec<Exercise>> {
    let exercises: Vec<Exercise> = serde_json::from_str(json)?;
    Ok(exercises)
}
