use crate::state::{AppState, CameraPreset};
use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};
use cocos_core::{BodyArea, Category, TimerPhase};

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(EguiPrimaryContextPass, render_studio_ui);
    }
}

// Phase 1 Dark Athletic Studio Design Tokens
const CANVAS: egui::Color32 = egui::Color32::from_rgb(14, 17, 22);
const SURFACE: egui::Color32 = egui::Color32::from_rgb(22, 27, 34);
const RECESSED: egui::Color32 = egui::Color32::from_rgb(10, 13, 18);
const BORDER: egui::Color32 = egui::Color32::from_rgb(38, 45, 56);
const INK_PRIMARY: egui::Color32 = egui::Color32::from_rgb(240, 244, 248);
const INK_MUTED: egui::Color32 = egui::Color32::from_rgb(139, 149, 165);
const TEAL_CTA: egui::Color32 = egui::Color32::from_rgb(45, 212, 191);
const EMERALD: egui::Color32 = egui::Color32::from_rgb(52, 211, 153);
const AMBER: egui::Color32 = egui::Color32::from_rgb(251, 191, 36);
const CORAL: egui::Color32 = egui::Color32::from_rgb(248, 113, 113);

fn apply_studio_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = SURFACE;
    visuals.panel_fill = SURFACE;
    visuals.extreme_bg_color = RECESSED;
    visuals.faint_bg_color = CANVAS;
    visuals.widgets.noninteractive.bg_fill = SURFACE;
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, BORDER);
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, INK_PRIMARY);
    visuals.widgets.inactive.bg_fill = RECESSED;
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, BORDER);
    visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(30, 38, 48);
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, TEAL_CTA);
    visuals.widgets.active.bg_fill = TEAL_CTA;
    visuals.selection.bg_fill = egui::Color32::from_rgba_unmultiplied(45, 212, 191, 40);
    visuals.selection.stroke = egui::Stroke::new(1.0, TEAL_CTA);
    ctx.set_visuals(visuals);
}

fn render_studio_ui(mut contexts: EguiContexts, mut state: ResMut<AppState>) {
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    apply_studio_theme(ctx);

    let mut viewport_ui = egui::Ui::new(
        ctx.clone(),
        "viewport".into(),
        egui::UiBuilder::new()
            .layer_id(egui::LayerId::background())
            .max_rect(ctx.viewport_rect()),
    );

    // Top Studio Header Bar
    egui::Panel::top("cocos_top_bar")
        .frame(
            egui::Frame::new()
                .fill(SURFACE)
                .stroke(egui::Stroke::new(1.0, BORDER))
                .inner_margin(egui::Margin::symmetric(16, 10)),
        )
        .show(&mut viewport_ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("COCOS")
                        .size(18.0)
                        .strong()
                        .color(TEAL_CTA),
                );
                ui.label(
                    egui::RichText::new("Movement & Stretching Studio")
                        .size(13.0)
                        .color(INK_MUTED),
                );
                ui.separator();
                ui.label(
                    egui::RichText::new(format!("{} movements", state.total_count))
                        .size(12.0)
                        .color(EMERALD),
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    for (label, preset) in [
                        ("Back", CameraPreset::Back),
                        ("Side", CameraPreset::Side),
                        ("Front", CameraPreset::Front),
                        ("3/4", CameraPreset::ThreeQuarter),
                    ] {
                        if ui.button(label).clicked() {
                            state.camera_preset = Some(preset);
                        }
                    }
                    ui.separator();
                    for speed in [1.5_f32, 1.0, 0.5] {
                        let selected = (state.playback_speed - speed).abs() < 0.01;
                        if ui.selectable_label(selected, format!("{speed}x")).clicked() {
                            state.playback_speed = speed;
                        }
                    }
                    let play_label = if state.playback_paused {
                        "▶ Play"
                    } else {
                        "⏸ Pause"
                    };
                    if ui.button(play_label).clicked() {
                        state.playback_paused = !state.playback_paused;
                    }
                });
            });
        });

    // Left Panel: Search, Filters & 435-Movement Library
    egui::Panel::left("cocos_library_panel")
        .default_size(290.0)
        .min_size(250.0)
        .frame(
            egui::Frame::new()
                .fill(SURFACE)
                .stroke(egui::Stroke::new(1.0, BORDER))
                .inner_margin(egui::Margin::same(12)),
        )
        .show(&mut viewport_ui, |ui| {
            ui.label(
                egui::RichText::new("LIBRARY")
                    .size(11.0)
                    .strong()
                    .color(INK_MUTED),
            );
            ui.add_space(6.0);

            let search_resp = ui.add(
                egui::TextEdit::singleline(&mut state.search_query)
                    .hint_text("Search 435 movements or muscles...")
                    .desired_width(f32::INFINITY),
            );
            if search_resp.changed() {
                state.refresh_search();
            }

            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                let mut changed = false;
                if ui
                    .selectable_label(state.filter_category.is_none(), "All")
                    .clicked()
                {
                    state.filter_category = None;
                    changed = true;
                }
                for (label, cat) in [
                    ("Stretch", Category::Stretch),
                    ("Mobility", Category::Mobility),
                    ("Strength", Category::Strength),
                ] {
                    if ui
                        .selectable_label(state.filter_category == Some(cat), label)
                        .clicked()
                    {
                        state.filter_category = Some(cat);
                        changed = true;
                    }
                }
                if changed {
                    state.refresh_search();
                }
            });

            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let mut changed = false;
                if ui
                    .selectable_label(state.filter_body_area.is_none(), "Any Area")
                    .clicked()
                {
                    state.filter_body_area = None;
                    changed = true;
                }
                for (label, area) in [
                    ("Neck", BodyArea::Neck),
                    ("Shoulders", BodyArea::Shoulders),
                    ("Back", BodyArea::Back),
                    ("Hips", BodyArea::Hips),
                    ("Legs", BodyArea::Legs),
                    ("Core", BodyArea::Core),
                ] {
                    if ui
                        .selectable_label(state.filter_body_area == Some(area), label)
                        .clicked()
                    {
                        state.filter_body_area = Some(area);
                        changed = true;
                    }
                }
                if changed {
                    state.refresh_search();
                }
            });

            ui.add_space(8.0);
            ui.label(
                egui::RichText::new(format!("{} shown", state.exercises.len()))
                    .size(11.0)
                    .color(INK_MUTED),
            );
            ui.separator();

            let mut clicked_exercise = None;
            egui::ScrollArea::vertical().show(ui, |ui| {
                for ex in &state.exercises {
                    let is_selected = state.selected.as_ref().is_some_and(|s| s.id == ex.id);
                    let resp = ui.selectable_label(is_selected, &ex.name);
                    if resp.clicked() {
                        clicked_exercise = Some(ex.clone());
                    }
                }
            });
            if let Some(ex) = clicked_exercise {
                state.select_exercise(ex);
            }
        });

    // Right Panel: Form Cues, Mistakes & Guided Tempo Timer
    egui::Panel::right("cocos_inspector_panel")
        .default_size(320.0)
        .min_size(280.0)
        .frame(
            egui::Frame::new()
                .fill(SURFACE)
                .stroke(egui::Stroke::new(1.0, BORDER))
                .inner_margin(egui::Margin::same(16)),
        )
        .show(&mut viewport_ui, |ui| {
            let Some(ex) = state.selected.clone() else {
                ui.label("Select a movement from the library.");
                return;
            };

            ui.label(
                egui::RichText::new(&ex.name)
                    .size(18.0)
                    .strong()
                    .color(INK_PRIMARY),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(ex.category.as_str().to_uppercase())
                        .size(11.0)
                        .color(TEAL_CTA),
                );
                ui.label(egui::RichText::new("•").color(INK_MUTED));
                ui.label(
                    egui::RichText::new(ex.body_area.as_str().to_uppercase())
                        .size(11.0)
                        .color(INK_MUTED),
                );
            });

            ui.add_space(12.0);
            egui::Frame::new()
                .fill(RECESSED)
                .stroke(egui::Stroke::new(1.0, BORDER))
                .corner_radius(6.0)
                .inner_margin(egui::Margin::same(12))
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new("GUIDED TEMPO TIMER")
                            .size(11.0)
                            .strong()
                            .color(INK_MUTED),
                    );
                    ui.add_space(4.0);

                    let (phase_text, phase_color) = match state.timer.phase {
                        TimerPhase::Idle => ("READY", INK_MUTED),
                        TimerPhase::Prep => ("GET READY", AMBER),
                        TimerPhase::Eccentric => ("LOWER / ENTER", TEAL_CTA),
                        TimerPhase::Hold => ("HOLD POSTURE", EMERALD),
                        TimerPhase::Concentric => ("RETURN", TEAL_CTA),
                        TimerPhase::Rest => ("REST", AMBER),
                        TimerPhase::Completed => ("COMPLETED", EMERALD),
                    };

                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(phase_text)
                                .size(15.0)
                                .strong()
                                .color(phase_color),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new(format!(
                                    "{:.1}s",
                                    state.timer.phase_remaining_secs.max(0.0)
                                ))
                                .size(18.0)
                                .monospace()
                                .strong()
                                .color(INK_PRIMARY),
                            );
                        });
                    });

                    ui.label(
                        egui::RichText::new(format!(
                            "Set {}/{}  •  Rep {}/{}  •  Tempo {}-{}-{}",
                            state.timer.current_set,
                            state.timer.total_sets,
                            state.timer.current_rep,
                            state.timer.total_reps,
                            state.timer.tempo.eccentric_secs,
                            state.timer.tempo.hold_secs,
                            state.timer.tempo.concentric_secs
                        ))
                        .size(12.0)
                        .monospace()
                        .color(INK_MUTED),
                    );

                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("Start").clicked() {
                            state.timer.start();
                        }
                        let pause_lbl = if state.timer.paused {
                            "Resume"
                        } else {
                            "Pause"
                        };
                        if ui.button(pause_lbl).clicked() {
                            state.timer.toggle_pause();
                        }
                    });
                });

            ui.add_space(12.0);
            ui.label(
                egui::RichText::new("TARGET MUSCLES")
                    .size(11.0)
                    .strong()
                    .color(INK_MUTED),
            );
            ui.label(
                egui::RichText::new(ex.primary_muscles.join(", "))
                    .size(13.0)
                    .color(EMERALD),
            );

            ui.add_space(12.0);
            ui.label(
                egui::RichText::new("FORM CUES")
                    .size(11.0)
                    .strong()
                    .color(INK_MUTED),
            );
            for cue in &ex.cues {
                ui.label(
                    egui::RichText::new(format!("• {cue}"))
                        .size(13.0)
                        .color(INK_PRIMARY),
                );
            }

            ui.add_space(12.0);
            ui.label(
                egui::RichText::new("AVOID")
                    .size(11.0)
                    .strong()
                    .color(CORAL),
            );
            for mistake in &ex.common_mistakes {
                ui.label(
                    egui::RichText::new(format!("× {mistake}"))
                        .size(13.0)
                        .color(INK_MUTED),
                );
            }

            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                ui.label(
                    egui::RichText::new(&state.status_note)
                        .size(11.0)
                        .color(INK_MUTED),
                );
            });
        });
}
