use crate::error::{CocosError, Result};
use crate::models::{BodyArea, Category, Exercise, Tempo};
use serde::Deserialize;
use std::collections::HashSet;

#[derive(Deserialize)]
struct GltfHeaderJson {
    #[serde(default)]
    animations: Vec<GltfAnimName>,
}

#[derive(Deserialize)]
struct GltfAnimName {
    name: Option<String>,
}

/// Extracts all named animation clips from a binary `.glb` (glTF 2.0) buffer.
pub fn discover_glb_animations(glb_bytes: &[u8]) -> Result<Vec<String>> {
    if glb_bytes.len() < 20 || &glb_bytes[0..4] != b"glTF" {
        return Err(CocosError::Validation("invalid glb header".to_string()));
    }
    let json_len =
        u32::from_le_bytes([glb_bytes[12], glb_bytes[13], glb_bytes[14], glb_bytes[15]]) as usize;
    let json_end = 20usize
        .checked_add(json_len)
        .ok_or_else(|| CocosError::Validation("glb json chunk overflow".to_string()))?;
    if json_end > glb_bytes.len() {
        return Err(CocosError::Validation(
            "glb json chunk exceeds file size".to_string(),
        ));
    }

    let parsed: GltfHeaderJson = serde_json::from_slice(&glb_bytes[20..json_end])?;
    let names = parsed
        .animations
        .into_iter()
        .filter_map(|a| a.name)
        .filter(|n| !n.trim().is_empty())
        .collect();
    Ok(names)
}

/// Merges curated `starter` exercises with any additional animation clips found in `exercises.glb`.
pub fn build_catalog_from_glb(
    starter: &[Exercise],
    clip_names: &[String],
    glb_path: &str,
) -> Vec<Exercise> {
    let mut catalog = starter.to_vec();
    let mut seen_clips: HashSet<String> = starter.iter().map(|e| e.anim_clip.clone()).collect();

    for clip in clip_names {
        if !seen_clips.insert(clip.clone()) {
            continue;
        }
        let lower = clip.to_ascii_lowercase();
        let category = infer_category(&lower);
        let body_area = infer_body_area(&lower);
        let default_hold_secs = if category == Category::Stretch { 30 } else { 2 };
        let default_reps = if category == Category::Stretch { 2 } else { 10 };

        catalog.push(Exercise {
            id: clip.clone(),
            name: humanize_clip_name(clip),
            category,
            body_area,
            primary_muscles: vec![default_muscle_label(body_area).to_string()],
            secondary_muscles: Vec::new(),
            glb_path: glb_path.to_string(),
            anim_clip: clip.clone(),
            default_hold_secs,
            default_reps,
            tempo: Tempo {
                eccentric_secs: 3,
                hold_secs: if category == Category::Stretch { 30 } else { 2 },
                concentric_secs: 2,
            },
            cues: vec![
                "Move smoothly through a pain-free range of motion.".to_string(),
                "Maintain steady breathing and controlled posture.".to_string(),
            ],
            common_mistakes: vec!["Rushing through reps or holding your breath.".to_string()],
        });
    }

    catalog
}

fn humanize_clip_name(clip: &str) -> String {
    clip.split(['-', '_'])
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn infer_category(lower: &str) -> Category {
    if lower.contains("stretch")
        || lower.contains("pose")
        || lower.contains("fold")
        || lower.contains("cobra")
        || lower.contains("pigeon")
        || lower.contains("butterfly")
        || lower.contains("tilt")
    {
        Category::Stretch
    } else if lower.contains("squat")
        || lower.contains("lunge")
        || lower.contains("plank")
        || lower.contains("curl")
        || lower.contains("press")
        || lower.contains("bridge")
        || lower.contains("raise")
        || lower.contains("dead-bug")
        || lower.contains("crunch")
        || lower.contains("push")
    {
        Category::Strength
    } else {
        Category::Mobility
    }
}

fn infer_body_area(lower: &str) -> BodyArea {
    if lower.contains("neck")
        || lower.contains("chin")
        || lower.contains("trap")
        || lower.contains("levator")
    {
        BodyArea::Neck
    } else if lower.contains("shoulder")
        || lower.contains("arm")
        || lower.contains("scap")
        || lower.contains("wrist")
        || lower.contains("elbow")
        || lower.contains("tricep")
        || lower.contains("bicep")
        || lower.contains("chest")
    {
        BodyArea::Shoulders
    } else if lower.contains("back")
        || lower.contains("cat-cow")
        || lower.contains("thoracic")
        || lower.contains("cobra")
        || lower.contains("sphinx")
        || lower.contains("open-book")
        || lower.contains("twist")
        || lower.contains("thread")
    {
        BodyArea::Back
    } else if lower.contains("hip")
        || lower.contains("glute")
        || lower.contains("pigeon")
        || lower.contains("clam")
        || lower.contains("hydrant")
        || lower.contains("pelvic")
        || lower.contains("figure-four")
    {
        BodyArea::Hips
    } else if lower.contains("leg")
        || lower.contains("squat")
        || lower.contains("lunge")
        || lower.contains("hamstring")
        || lower.contains("calf")
        || lower.contains("ankle")
        || lower.contains("knee")
        || lower.contains("quad")
        || lower.contains("toe")
    {
        BodyArea::Legs
    } else if lower.contains("core")
        || lower.contains("dead-bug")
        || lower.contains("plank")
        || lower.contains("boat")
        || lower.contains("crunch")
        || lower.contains("bird-dog")
    {
        BodyArea::Core
    } else {
        BodyArea::FullBody
    }
}

fn default_muscle_label(area: BodyArea) -> &'static str {
    match area {
        BodyArea::Neck => "Cervical & Upper Trapezius",
        BodyArea::Shoulders => "Deltoids & Scapular Stabilizers",
        BodyArea::Back => "Thoracic & Lumbar Spine",
        BodyArea::Hips => "Hip Flexors & Glutes",
        BodyArea::Legs => "Quadriceps, Hamstrings & Calves",
        BodyArea::Core => "Abdominals & Deep Core",
        BodyArea::FullBody => "Full-Body Coordination",
    }
}
