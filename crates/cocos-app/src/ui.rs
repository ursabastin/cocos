use crate::state::{AppSection, AppState, CameraPreset, ThemeMode};
use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};
use cocos_core::{BodyArea, Category, Routine, RoutineItem, TimerPhase};

const FONT_DISPLAY: &[u8] = include_bytes!("../../../assets/fonts/PlusJakartaSans.ttf");
const FONT_INTER: &[u8] = include_bytes!("../../../assets/fonts/Inter.ttf");
const FONT_MONO: &[u8] = include_bytes!("../../../assets/fonts/JetBrainsMono-Medium.ttf");

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FontsLoaded>()
            .add_systems(EguiPrimaryContextPass, render_studio_ui);
    }
}

#[derive(Resource, Default)]
struct FontsLoaded(bool);

#[derive(Clone, Copy)]
struct Palette {
    canvas: egui::Color32,
    surface: egui::Color32,
    surface_hover: egui::Color32,
    recessed: egui::Color32,
    hairline: egui::Color32,
    shadow: egui::Shadow,
    ink_primary: egui::Color32,
    ink_secondary: egui::Color32,
    ink_muted: egui::Color32,
    accent: egui::Color32,
    accent_ink: egui::Color32,
    accent_tint: egui::Color32,
    emerald: egui::Color32,
    emerald_tint: egui::Color32,
    amber: egui::Color32,
    coral: egui::Color32,
    coral_tint: egui::Color32,
}

impl Palette {
    fn from_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self {
                canvas: egui::Color32::from_rgb(247, 247, 248),
                surface: egui::Color32::from_rgba_premultiplied(255, 255, 255, 246),
                surface_hover: egui::Color32::from_rgb(244, 244, 246),
                recessed: egui::Color32::from_rgb(240, 241, 244),
                hairline: egui::Color32::from_rgba_unmultiplied(24, 24, 27, 18),
                shadow: egui::Shadow {
                    offset: [0, 8],
                    blur: 24,
                    spread: 0,
                    color: egui::Color32::from_rgba_unmultiplied(15, 23, 42, 18),
                },
                ink_primary: egui::Color32::from_rgb(24, 24, 27),
                ink_secondary: egui::Color32::from_rgb(82, 82, 91),
                ink_muted: egui::Color32::from_rgb(161, 161, 170),
                accent: egui::Color32::from_rgb(13, 148, 136),
                accent_ink: egui::Color32::WHITE,
                accent_tint: egui::Color32::from_rgb(230, 247, 245),
                emerald: egui::Color32::from_rgb(5, 150, 105),
                emerald_tint: egui::Color32::from_rgb(236, 253, 245),
                amber: egui::Color32::from_rgb(217, 119, 6),
                coral: egui::Color32::from_rgb(220, 38, 38),
                coral_tint: egui::Color32::from_rgb(254, 242, 242),
            },
            ThemeMode::Dark => Self {
                canvas: egui::Color32::from_rgb(17, 18, 21),
                surface: egui::Color32::from_rgba_premultiplied(25, 27, 32, 242),
                surface_hover: egui::Color32::from_rgb(34, 37, 44),
                recessed: egui::Color32::from_rgb(32, 35, 42),
                hairline: egui::Color32::from_rgba_unmultiplied(255, 255, 255, 20),
                shadow: egui::Shadow {
                    offset: [0, 10],
                    blur: 28,
                    spread: 0,
                    color: egui::Color32::from_rgba_unmultiplied(0, 0, 0, 95),
                },
                ink_primary: egui::Color32::from_rgb(244, 244, 245),
                ink_secondary: egui::Color32::from_rgb(161, 161, 170),
                ink_muted: egui::Color32::from_rgb(113, 113, 122),
                accent: egui::Color32::from_rgb(45, 212, 191),
                accent_ink: egui::Color32::from_rgb(9, 16, 20),
                accent_tint: egui::Color32::from_rgba_premultiplied(12, 42, 40, 220),
                emerald: egui::Color32::from_rgb(52, 211, 153),
                emerald_tint: egui::Color32::from_rgba_premultiplied(12, 40, 30, 220),
                amber: egui::Color32::from_rgb(251, 191, 36),
                coral: egui::Color32::from_rgb(248, 113, 113),
                coral_tint: egui::Color32::from_rgba_premultiplied(45, 20, 22, 220),
            },
        }
    }
}

fn display_family() -> egui::FontFamily {
    egui::FontFamily::Name("Display".into())
}

fn load_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "PlusJakartaSans".to_owned(),
        egui::FontData::from_static(FONT_DISPLAY).into(),
    );
    fonts.font_data.insert(
        "Inter".to_owned(),
        egui::FontData::from_static(FONT_INTER).into(),
    );
    fonts.font_data.insert(
        "JetBrainsMono".to_owned(),
        egui::FontData::from_static(FONT_MONO).into(),
    );

    fonts
        .families
        .insert(display_family(), vec!["PlusJakartaSans".to_owned()]);
    if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
        family.insert(0, "Inter".to_owned());
    }
    if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
        family.insert(0, "JetBrainsMono".to_owned());
    }
    ctx.set_fonts(fonts);
}

fn apply_theme(ctx: &egui::Context, mode: ThemeMode, pal: Palette) {
    let egui_theme = match mode {
        ThemeMode::Light => egui::Theme::Light,
        ThemeMode::Dark => egui::Theme::Dark,
    };
    ctx.set_theme(egui_theme);

    let mut style = (*ctx.style_of(egui_theme)).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 7.0);
    style.spacing.scroll = egui::style::ScrollStyle {
        bar_width: 4.0,
        handle_min_length: 28.0,
        ..Default::default()
    };

    let mut visuals = match mode {
        ThemeMode::Light => egui::Visuals::light(),
        ThemeMode::Dark => egui::Visuals::dark(),
    };
    visuals.window_fill = pal.surface;
    visuals.panel_fill = pal.canvas;
    visuals.extreme_bg_color = pal.recessed;
    visuals.faint_bg_color = pal.canvas;
    visuals.window_corner_radius = egui::CornerRadius::same(16);

    visuals.widgets.noninteractive.bg_fill = pal.surface;
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, pal.hairline);
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, pal.ink_primary);
    visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::same(10);

    visuals.widgets.inactive.bg_fill = pal.recessed;
    visuals.widgets.inactive.bg_stroke = egui::Stroke::NONE;
    visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, pal.ink_secondary);
    visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(10);

    visuals.widgets.hovered.bg_fill = pal.surface_hover;
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, pal.hairline);
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, pal.ink_primary);
    visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(10);

    visuals.widgets.active.bg_fill = pal.accent;
    visuals.widgets.active.bg_stroke = egui::Stroke::NONE;
    visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0, pal.accent_ink);
    visuals.widgets.active.corner_radius = egui::CornerRadius::same(10);

    visuals.selection.bg_fill = pal.accent_tint;
    visuals.selection.stroke = egui::Stroke::new(1.0, pal.accent);

    style.visuals = visuals;
    ctx.set_style_of(egui_theme, style);
}

fn floating_card(pal: Palette, radius: u8, padding: i8) -> egui::Frame {
    egui::Frame::new()
        .fill(pal.surface)
        .stroke(egui::Stroke::new(1.0, pal.hairline))
        .shadow(pal.shadow)
        .corner_radius(radius)
        .inner_margin(egui::Margin::same(padding))
}

fn render_studio_ui(
    mut contexts: EguiContexts,
    mut state: ResMut<AppState>,
    mut fonts_loaded: ResMut<FontsLoaded>,
) {
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    if !fonts_loaded.0 {
        load_fonts(ctx);
        fonts_loaded.0 = true;
        return;
    }

    let pal = Palette::from_mode(state.theme);
    if state.theme_dirty {
        apply_theme(ctx, state.theme, pal);
        state.theme_dirty = false;
    }

    let screen = ctx.viewport_rect();

    // Full-canvas background for non-3D sections
    if state.section != AppSection::Studio {
        let mut bg_ui = egui::Ui::new(
            ctx.clone(),
            "page_bg".into(),
            egui::UiBuilder::new()
                .layer_id(egui::LayerId::background())
                .max_rect(screen),
        );
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(pal.canvas))
            .show(&mut bg_ui, |_| {});
    }

    render_floating_header(ctx, &mut state, pal);
    render_floating_nav_rail(ctx, &mut state, pal);

    match state.section {
        AppSection::Studio => {
            render_floating_library_drawer(ctx, &mut state, pal, screen.height());
            render_floating_coach_card(ctx, &mut state, pal, screen.height());
            render_floating_transport_pill(ctx, &mut state, pal);
        }
        AppSection::Library => render_library_page(ctx, &mut state, pal, screen),
        AppSection::Routines => render_routines_page(ctx, &mut state, pal, screen),
        AppSection::History => render_history_page(ctx, &mut state, pal, screen),
    }
}

fn render_floating_header(ctx: &egui::Context, state: &mut AppState, pal: Palette) {
    // Top-left floating brand pill
    egui::Area::new(egui::Id::new("cocos_brand_pill"))
        .anchor(egui::Align2::LEFT_TOP, egui::vec2(16.0, 14.0))
        .show(ctx, |ui| {
            floating_card(pal, 24, 6).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(4.0);
                    let (mark_rect, _) =
                        ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::hover());
                    let p = ui.painter_at(mark_rect);
                    p.circle_filled(mark_rect.center(), 10.0, pal.accent_tint);
                    p.circle_stroke(mark_rect.center(), 5.5, egui::Stroke::new(1.8, pal.accent));
                    p.circle_filled(mark_rect.center(), 2.2, pal.accent);

                    ui.label(
                        egui::RichText::new("Cocos")
                            .family(display_family())
                            .size(15.5)
                            .strong()
                            .color(pal.ink_primary),
                    );
                    let sec_title = match state.section {
                        AppSection::Studio => "Studio",
                        AppSection::Library => "Library",
                        AppSection::Routines => "Routines",
                        AppSection::History => "History",
                    };
                    ui.label(
                        egui::RichText::new(format!("·  {sec_title}"))
                            .size(12.5)
                            .color(pal.ink_secondary),
                    );
                    ui.add_space(6.0);
                });
            });
        });

    // Top-right floating studio controls pill
    egui::Area::new(egui::Id::new("cocos_top_controls"))
        .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-16.0, 14.0))
        .show(ctx, |ui| {
            floating_card(pal, 24, 5).show(ui, |ui| {
                ui.horizontal(|ui| {
                    if state.section == AppSection::Studio {
                        for (label, preset) in [
                            ("Auto", CameraPreset::Auto),
                            ("3/4", CameraPreset::ThreeQuarter),
                            ("Front", CameraPreset::Front),
                            ("Side", CameraPreset::Side),
                            ("Back", CameraPreset::Back),
                        ] {
                            let active = state.active_preset == preset;
                            if pill_button(ui, label, active, pal).clicked() {
                                state.set_camera_preset(preset);
                            }
                        }

                        ui.add_space(2.0);
                        let lock_lbl = if state.mannequin_locked {
                            "Locked"
                        } else {
                            "Free Orbit"
                        };
                        if pill_button(ui, lock_lbl, state.mannequin_locked, pal).clicked() {
                            state.mannequin_locked = !state.mannequin_locked;
                        }
                    }

                    let theme_lbl = match state.theme {
                        ThemeMode::Light => "Dark",
                        ThemeMode::Dark => "Light",
                    };
                    if pill_button(ui, theme_lbl, false, pal).clicked() {
                        state.theme = match state.theme {
                            ThemeMode::Light => ThemeMode::Dark,
                            ThemeMode::Dark => ThemeMode::Light,
                        };
                        state.theme_dirty = true;
                    }
                });
            });
        });
}

fn render_floating_nav_rail(ctx: &egui::Context, state: &mut AppState, pal: Palette) {
    egui::Area::new(egui::Id::new("cocos_nav_dock"))
        .anchor(egui::Align2::LEFT_TOP, egui::vec2(16.0, 68.0))
        .show(ctx, |ui| {
            floating_card(pal, 16, 8).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 6.0;
                    for (idx, (label, sec)) in [
                        ("Studio", AppSection::Studio),
                        ("Library", AppSection::Library),
                        ("Routines", AppSection::Routines),
                        ("History", AppSection::History),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let active = state.section == sec;
                        let (fill, fg) = if active {
                            (pal.accent_tint, pal.accent)
                        } else {
                            (egui::Color32::TRANSPARENT, pal.ink_secondary)
                        };

                        let (rect, resp) =
                            ui.allocate_exact_size(egui::vec2(52.0, 50.0), egui::Sense::click());
                        if resp.hovered() && !active {
                            ui.painter().rect_filled(rect, 10.0, pal.surface_hover);
                        } else {
                            ui.painter().rect_filled(rect, 10.0, fill);
                        }

                        let icon_center = egui::pos2(rect.center().x, rect.top() + 18.0);
                        paint_nav_icon(ui.painter(), icon_center, idx, fg);

                        ui.painter().text(
                            egui::pos2(rect.center().x, rect.bottom() - 10.0),
                            egui::Align2::CENTER_CENTER,
                            label,
                            egui::FontId::proportional(10.5),
                            fg,
                        );

                        if resp.clicked() {
                            state.section = sec;
                            if sec == AppSection::History {
                                state.refresh_history();
                            } else if sec == AppSection::Routines {
                                state.refresh_routines();
                            }
                        }
                    }
                });
            });
        });
}

fn paint_nav_icon(p: &egui::Painter, c: egui::Pos2, idx: usize, color: egui::Color32) {
    let stroke = egui::Stroke::new(1.6, color);
    match idx {
        // Studio: concentric circle/figure focus
        0 => {
            p.circle_stroke(c, 7.0, stroke);
            p.circle_filled(c, 2.2, color);
        }
        // Library: 2x2 rounded grid
        1 => {
            for (dx, dy) in [(-4.5, -4.5), (4.5, -4.5), (-4.5, 4.5), (4.5, 4.5)] {
                let r = egui::Rect::from_center_size(c + egui::vec2(dx, dy), egui::vec2(6.0, 6.0));
                p.rect_stroke(r, 1.5, stroke, egui::StrokeKind::Middle);
            }
        }
        // Routines: stacked lines
        2 => {
            for dy in [-4.5, 0.0, 4.5] {
                p.line_segment([c + egui::vec2(-6.5, dy), c + egui::vec2(6.5, dy)], stroke);
            }
        }
        // History: clock arc
        _ => {
            p.circle_stroke(c, 7.0, stroke);
            p.line_segment([c, c + egui::vec2(0.0, -4.0)], stroke);
            p.line_segment([c, c + egui::vec2(3.5, 1.5)], stroke);
        }
    }
}

fn render_floating_library_drawer(
    ctx: &egui::Context,
    state: &mut AppState,
    pal: Palette,
    screen_h: f32,
) {
    let drawer_h = (screen_h - 86.0).max(260.0);
    egui::Area::new(egui::Id::new("cocos_studio_drawer"))
        .fixed_pos(egui::pos2(94.0, 68.0))
        .show(ctx, |ui| {
            floating_card(pal, 16, 14).show(ui, |ui| {
                ui.set_width(252.0);
                ui.set_height(drawer_h - 28.0);

                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("MOVEMENTS")
                            .size(10.5)
                            .strong()
                            .color(pal.ink_muted),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!("{}", state.exercises.len()))
                                .size(11.0)
                                .monospace()
                                .color(pal.ink_secondary),
                        );
                    });
                });

                render_filter_controls(ui, state, pal, true);
                ui.add_space(2.0);

                let mut clicked_exercise = None;
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        for ex in &state.exercises {
                            let is_selected =
                                state.selected.as_ref().is_some_and(|s| s.id == ex.id);
                            let (fill, title_col) = if is_selected {
                                (pal.accent_tint, pal.accent)
                            } else {
                                (egui::Color32::TRANSPARENT, pal.ink_primary)
                            };

                            let resp = egui::Frame::new()
                                .fill(fill)
                                .corner_radius(10.0)
                                .inner_margin(egui::Margin::symmetric(10, 8))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        egui::RichText::new(&ex.name)
                                            .size(13.0)
                                            .strong()
                                            .color(title_col),
                                    );
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{}  ·  {}",
                                            capitalize(ex.category.as_str()),
                                            ex.body_area.as_str().replace('_', " ")
                                        ))
                                        .size(11.0)
                                        .color(pal.ink_muted),
                                    );
                                })
                                .response
                                .interact(egui::Sense::click());

                            if resp.clicked() {
                                clicked_exercise = Some(ex.clone());
                            }
                        }
                    });

                if let Some(ex) = clicked_exercise {
                    state.select_exercise(ex);
                }
            });
        });
}

fn render_floating_coach_card(
    ctx: &egui::Context,
    state: &mut AppState,
    pal: Palette,
    screen_h: f32,
) {
    let card_h = (screen_h - 86.0).max(260.0);
    egui::Area::new(egui::Id::new("cocos_coach_card"))
        .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-16.0, 68.0))
        .show(ctx, |ui| {
            floating_card(pal, 16, 18).show(ui, |ui| {
                ui.set_width(316.0);
                ui.set_height(card_h - 36.0);

                let Some(ex) = state.selected.clone() else {
                    ui.label(
                        egui::RichText::new("Select a movement to begin.").color(pal.ink_secondary),
                    );
                    return;
                };

                ui.label(
                    egui::RichText::new(&ex.name)
                        .family(display_family())
                        .size(20.0)
                        .strong()
                        .color(pal.ink_primary),
                );
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    pill_badge(
                        ui,
                        &ex.category.as_str().to_uppercase(),
                        pal.accent,
                        pal.accent_tint,
                    );
                    pill_badge(
                        ui,
                        &ex.body_area.as_str().replace('_', " ").to_uppercase(),
                        pal.ink_secondary,
                        pal.recessed,
                    );
                });

                ui.add_space(8.0);

                // Recessed Timer Sub-Card
                egui::Frame::new()
                    .fill(pal.recessed)
                    .corner_radius(12.0)
                    .inner_margin(egui::Margin::same(14))
                    .show(ui, |ui| {
                        let (phase_text, phase_color) = match state.timer.phase {
                            TimerPhase::Idle => ("READY", pal.ink_muted),
                            TimerPhase::Prep => ("GET READY", pal.amber),
                            TimerPhase::Eccentric => ("LOWER / ENTER", pal.accent),
                            TimerPhase::Hold => ("HOLD POSTURE", pal.emerald),
                            TimerPhase::Concentric => ("RETURN", pal.accent),
                            TimerPhase::Rest => ("REST", pal.amber),
                            TimerPhase::Completed => ("COMPLETE", pal.emerald),
                        };

                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(phase_text)
                                    .size(11.0)
                                    .strong()
                                    .color(phase_color),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{:.1}s",
                                            state.timer.phase_remaining_secs.max(0.0)
                                        ))
                                        .size(28.0)
                                        .monospace()
                                        .strong()
                                        .color(pal.ink_primary),
                                    );
                                },
                            );
                        });

                        let progress = if state.timer.total_reps > 0 {
                            f32::from(state.timer.current_rep - 1)
                                / f32::from(state.timer.total_reps)
                        } else {
                            0.0
                        };
                        ui.add(
                            egui::ProgressBar::new(progress)
                                .desired_height(4.0)
                                .fill(pal.accent),
                        );

                        ui.add_space(4.0);
                        ui.label(
                            egui::RichText::new(format!(
                                "SET {}/{}  ·  REP {}/{}  ·  TEMPO {}-{}-{}",
                                state.timer.current_set,
                                state.timer.total_sets,
                                state.timer.current_rep,
                                state.timer.total_reps,
                                state.timer.tempo.eccentric_secs,
                                state.timer.tempo.hold_secs,
                                state.timer.tempo.concentric_secs
                            ))
                            .size(11.0)
                            .monospace()
                            .color(pal.ink_muted),
                        );

                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            let start_btn = egui::Button::new(
                                egui::RichText::new("Start Session")
                                    .size(13.0)
                                    .strong()
                                    .color(pal.accent_ink),
                            )
                            .fill(pal.accent)
                            .corner_radius(10.0)
                            .min_size(egui::vec2(170.0, 36.0));
                            if ui.add(start_btn).clicked() {
                                state.timer.start();
                            }

                            let pause_lbl = if state.timer.paused {
                                "Resume"
                            } else {
                                "Pause"
                            };
                            let pause_btn = egui::Button::new(
                                egui::RichText::new(pause_lbl)
                                    .size(12.5)
                                    .color(pal.ink_primary),
                            )
                            .fill(pal.surface)
                            .corner_radius(10.0)
                            .min_size(egui::vec2(98.0, 36.0));
                            if ui.add(pause_btn).clicked() {
                                state.timer.toggle_pause();
                            }
                        });
                    });

                ui.add_space(8.0);

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new("TARGET MUSCLES")
                                .size(10.5)
                                .strong()
                                .color(pal.ink_muted),
                        );
                        ui.horizontal_wrapped(|ui| {
                            for m in &ex.primary_muscles {
                                pill_badge(ui, m, pal.emerald, pal.emerald_tint);
                            }
                        });

                        ui.add_space(10.0);
                        ui.label(
                            egui::RichText::new("FORM CUES")
                                .size(10.5)
                                .strong()
                                .color(pal.ink_muted),
                        );
                        for (idx, cue) in ex.cues.iter().enumerate() {
                            ui.horizontal_top(|ui| {
                                ui.label(
                                    egui::RichText::new(format!("{}.", idx + 1))
                                        .size(12.5)
                                        .monospace()
                                        .color(pal.accent),
                                );
                                ui.label(
                                    egui::RichText::new(cue).size(13.0).color(pal.ink_primary),
                                );
                            });
                        }

                        ui.add_space(10.0);
                        ui.label(
                            egui::RichText::new("AVOID")
                                .size(10.5)
                                .strong()
                                .color(pal.ink_muted),
                        );
                        for mistake in &ex.common_mistakes {
                            egui::Frame::new()
                                .fill(pal.coral_tint)
                                .corner_radius(8.0)
                                .inner_margin(egui::Margin::symmetric(10, 6))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        egui::RichText::new(mistake).size(12.0).color(pal.coral),
                                    );
                                });
                        }
                    });
            });
        });
}

fn render_floating_transport_pill(ctx: &egui::Context, state: &mut AppState, pal: Palette) {
    egui::Area::new(egui::Id::new("cocos_transport_pill"))
        .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -18.0))
        .show(ctx, |ui| {
            floating_card(pal, 24, 6).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(4.0);
                    let play_lbl = if state.playback_paused {
                        "Play"
                    } else {
                        "Pause"
                    };
                    if pill_button(ui, play_lbl, !state.playback_paused, pal).clicked() {
                        state.playback_paused = !state.playback_paused;
                    }

                    for speed in [0.5_f32, 1.0, 1.5] {
                        let active = (state.playback_speed - speed).abs() < 0.01;
                        if pill_button(ui, &format!("{speed}x"), active, pal).clicked() {
                            state.playback_speed = speed;
                        }
                    }

                    ui.add_space(4.0);
                    let orbit_note = if state.mannequin_locked {
                        "Locked view"
                    } else {
                        "Drag to orbit"
                    };
                    ui.label(
                        egui::RichText::new(orbit_note)
                            .size(11.5)
                            .color(pal.ink_muted),
                    );
                    ui.add_space(6.0);
                });
            });
        });
}

fn render_library_page(
    ctx: &egui::Context,
    state: &mut AppState,
    pal: Palette,
    screen: egui::Rect,
) {
    let rect = egui::Rect::from_min_max(
        egui::pos2(96.0, 68.0),
        egui::pos2(screen.right() - 24.0, screen.bottom() - 20.0),
    );
    egui::Area::new(egui::Id::new("cocos_library_page"))
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            ui.set_width(rect.width());
            ui.set_height(rect.height());

            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("Movement Library")
                        .family(display_family())
                        .size(26.0)
                        .strong()
                        .color(pal.ink_primary),
                );
                ui.add_space(8.0);
                pill_badge(
                    ui,
                    &format!("{} MOVEMENTS", state.total_count),
                    pal.accent,
                    pal.accent_tint,
                );
            });
            ui.label(
                egui::RichText::new("Click any movement to frame it in 3D Studio.")
                    .size(13.0)
                    .color(pal.ink_secondary),
            );
            ui.add_space(10.0);

            render_filter_controls(ui, state, pal, false);
            ui.add_space(12.0);

            let mut selected_for_studio = None;
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let cols = 3;
                    let spacing = 14.0;
                    let card_w = ((ui.available_width() - spacing * (cols as f32 - 1.0))
                        / cols as f32)
                        .max(200.0);

                    for chunk in state.exercises.chunks(cols) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = spacing;
                            for ex in chunk {
                                let resp = floating_card(pal, 14, 16)
                                    .show(ui, |ui| {
                                        ui.set_width(card_w - 32.0);
                                        ui.label(
                                            egui::RichText::new(&ex.name)
                                                .family(display_family())
                                                .size(14.5)
                                                .strong()
                                                .color(pal.ink_primary),
                                        );
                                        ui.add_space(4.0);
                                        ui.horizontal(|ui| {
                                            pill_badge(
                                                ui,
                                                &ex.category.as_str().to_uppercase(),
                                                pal.accent,
                                                pal.accent_tint,
                                            );
                                            pill_badge(
                                                ui,
                                                &ex.body_area
                                                    .as_str()
                                                    .replace('_', " ")
                                                    .to_uppercase(),
                                                pal.ink_secondary,
                                                pal.recessed,
                                            );
                                        });
                                        ui.add_space(6.0);
                                        ui.label(
                                            egui::RichText::new(ex.primary_muscles.join(", "))
                                                .size(12.0)
                                                .color(pal.ink_secondary),
                                        );
                                    })
                                    .response
                                    .interact(egui::Sense::click());

                                if resp.clicked() {
                                    selected_for_studio = Some(ex.clone());
                                }
                            }
                        });
                        ui.add_space(12.0);
                    }
                });

            if let Some(ex) = selected_for_studio {
                state.select_exercise(ex);
                state.section = AppSection::Studio;
            }
        });
}

fn render_routines_page(
    ctx: &egui::Context,
    state: &mut AppState,
    pal: Palette,
    screen: egui::Rect,
) {
    let rect = egui::Rect::from_min_max(
        egui::pos2(96.0, 68.0),
        egui::pos2(screen.right() - 24.0, screen.bottom() - 20.0),
    );
    egui::Area::new(egui::Id::new("cocos_routines_page"))
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            ui.set_width(rect.width());
            ui.set_height(rect.height());

            ui.label(
                egui::RichText::new("Routines & Flows")
                    .family(display_family())
                    .size(26.0)
                    .strong()
                    .color(pal.ink_primary),
            );
            ui.label(
                egui::RichText::new("Launch saved flows or create your own sequence.")
                    .size(13.0)
                    .color(pal.ink_secondary),
            );
            ui.add_space(16.0);

            ui.columns(2, |cols| {
                cols[0].label(
                    egui::RichText::new("SAVED ROUTINES")
                        .size(11.0)
                        .strong()
                        .color(pal.ink_muted),
                );
                cols[0].add_space(8.0);

                let mut launch_first_id: Option<String> = None;
                egui::ScrollArea::vertical()
                    .id_salt("saved_routines_scroll")
                    .show(&mut cols[0], |ui| {
                        for routine in &state.routines {
                            floating_card(pal, 14, 16).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(&routine.name)
                                            .family(display_family())
                                            .size(16.0)
                                            .strong()
                                            .color(pal.ink_primary),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            let btn = egui::Button::new(
                                                egui::RichText::new("Open in Studio")
                                                    .size(12.0)
                                                    .strong()
                                                    .color(pal.accent_ink),
                                            )
                                            .fill(pal.accent)
                                            .corner_radius(8.0);
                                            if ui.add(btn).clicked()
                                                && let Some(first) = routine.items.first()
                                            {
                                                launch_first_id = Some(first.exercise_id.clone());
                                            }
                                        },
                                    );
                                });
                                ui.label(
                                    egui::RichText::new(&routine.description)
                                        .size(12.5)
                                        .color(pal.ink_secondary),
                                );
                                ui.add_space(6.0);
                                for item in &routine.items {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "• {}  ({} sets × {})",
                                            item.exercise_id, item.sets, item.target_value
                                        ))
                                        .size(11.5)
                                        .monospace()
                                        .color(pal.ink_muted),
                                    );
                                }
                            });
                            ui.add_space(10.0);
                        }
                    });

                if let Some(ex_id) = launch_first_id
                    && let Some(ex) = state.exercises.iter().find(|e| e.id == ex_id).cloned()
                {
                    state.select_exercise(ex);
                    state.section = AppSection::Studio;
                }

                cols[1].label(
                    egui::RichText::new("CREATE NEW ROUTINE")
                        .size(11.0)
                        .strong()
                        .color(pal.ink_muted),
                );
                cols[1].add_space(8.0);

                floating_card(pal, 14, 18).show(&mut cols[1], |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        egui::RichText::new("Routine Name")
                            .size(12.0)
                            .color(pal.ink_secondary),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut state.new_routine_name)
                            .hint_text("e.g. Morning Spine Mobility")
                            .desired_width(f32::INFINITY),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new("Description")
                            .size(12.0)
                            .color(pal.ink_secondary),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut state.new_routine_desc)
                            .hint_text("Short focus note...")
                            .desired_width(f32::INFINITY),
                    );
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if let Some(sel) = &state.selected
                            && ui.button(format!("+ Add Current ({})", sel.name)).clicked()
                        {
                            let order = state.draft_routine_items.len() as u32;
                            state.draft_routine_items.push(RoutineItem {
                                exercise_id: sel.id.clone(),
                                order_index: order,
                                sets: 1,
                                target_value: sel.default_reps,
                                rest_seconds: 15,
                            });
                        }

                        let save_btn = egui::Button::new(
                            egui::RichText::new("Save Routine")
                                .size(12.0)
                                .strong()
                                .color(pal.accent_ink),
                        )
                        .fill(pal.accent)
                        .corner_radius(8.0);

                        if ui.add(save_btn).clicked()
                            && !state.new_routine_name.trim().is_empty()
                            && !state.draft_routine_items.is_empty()
                        {
                            let id = state
                                .new_routine_name
                                .trim()
                                .to_ascii_lowercase()
                                .replace(' ', "-");
                            let routine = Routine {
                                id,
                                name: state.new_routine_name.trim().to_string(),
                                description: state.new_routine_desc.trim().to_string(),
                                items: state.draft_routine_items.clone(),
                            };
                            if state.db.save_routine(&routine).is_ok() {
                                state.new_routine_name.clear();
                                state.new_routine_desc.clear();
                                state.draft_routine_items.clear();
                                state.refresh_routines();
                                state.status_note = "Saved custom routine locally".to_string();
                            }
                        }
                    });
                    ui.add_space(8.0);
                    for item in &state.draft_routine_items {
                        ui.label(
                            egui::RichText::new(format!(
                                "{}. {}",
                                item.order_index + 1,
                                item.exercise_id
                            ))
                            .size(12.0)
                            .monospace()
                            .color(pal.ink_primary),
                        );
                    }
                });
            });
        });
}

fn render_history_page(
    ctx: &egui::Context,
    state: &mut AppState,
    pal: Palette,
    screen: egui::Rect,
) {
    let rect = egui::Rect::from_min_max(
        egui::pos2(96.0, 68.0),
        egui::pos2(screen.right() - 24.0, screen.bottom() - 20.0),
    );
    egui::Area::new(egui::Id::new("cocos_history_page"))
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            ui.set_width(rect.width());
            ui.set_height(rect.height());

            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("Session History")
                        .family(display_family())
                        .size(26.0)
                        .strong()
                        .color(pal.ink_primary),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Refresh").clicked() {
                        state.refresh_history();
                    }
                });
            });
            ui.add_space(14.0);

            let total_sessions = state.recent_logs.len();
            let total_mins: u32 = state
                .recent_logs
                .iter()
                .map(|l| l.duration_seconds)
                .sum::<u32>()
                / 60;

            ui.columns(3, |cols| {
                stat_card(
                    &mut cols[0],
                    "COMPLETED SESSIONS",
                    &total_sessions.to_string(),
                    pal,
                );
                stat_card(&mut cols[1], "PRACTICE MINUTES", &format!("{total_mins} min"), pal);
                stat_card(&mut cols[2], "MOVEMENTS", &state.total_count.to_string(), pal);
            });

            ui.add_space(16.0);
            floating_card(pal, 14, 18).show(ui, |ui| {
                ui.set_width(ui.available_width());
                if state.recent_logs.is_empty() {
                    ui.label(
                        egui::RichText::new(
                            "No completed sessions logged yet. Start a guided timer in Studio to record your first session.",
                        )
                        .size(13.0)
                        .color(pal.ink_secondary),
                    );
                } else {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        for log in &state.recent_logs {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(&log.exercise_id)
                                        .size(13.0)
                                        .strong()
                                        .color(pal.ink_primary),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "{}s  ·  {}",
                                                log.duration_seconds, log.completed_at
                                            ))
                                            .size(12.0)
                                            .monospace()
                                            .color(pal.ink_muted),
                                        );
                                    },
                                );
                            });
                            ui.separator();
                        }
                    });
                }
            });
        });
}

fn render_filter_controls(ui: &mut egui::Ui, state: &mut AppState, pal: Palette, compact: bool) {
    egui::Frame::new()
        .fill(pal.recessed)
        .corner_radius(10.0)
        .inner_margin(egui::Margin::symmetric(10, 7))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut state.search_query)
                        .hint_text("Search 435 movements...")
                        .frame(egui::Frame::NONE)
                        .desired_width(ui.available_width() - 22.0),
                );
                if resp.changed() {
                    state.refresh_search();
                }
                if !state.search_query.is_empty()
                    && ui
                        .add(egui::Button::new("×").frame(false))
                        .on_hover_text("Clear search")
                        .clicked()
                {
                    state.search_query.clear();
                    state.refresh_search();
                }
            });
        });

    ui.add_space(2.0);
    ui.horizontal_wrapped(|ui| {
        let mut changed = false;
        if filter_chip(ui, "All", state.filter_category.is_none(), pal).clicked() {
            state.filter_category = None;
            changed = true;
        }
        for (label, cat) in [
            ("Stretch", Category::Stretch),
            ("Mobility", Category::Mobility),
            ("Strength", Category::Strength),
        ] {
            if filter_chip(ui, label, state.filter_category == Some(cat), pal).clicked() {
                state.filter_category = Some(cat);
                changed = true;
            }
        }

        if !compact {
            ui.add_space(6.0);
        }

        if filter_chip(ui, "Any", state.filter_body_area.is_none(), pal).clicked() {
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
            if filter_chip(ui, label, state.filter_body_area == Some(area), pal).clicked() {
                state.filter_body_area = Some(area);
                changed = true;
            }
        }
        if changed {
            state.refresh_search();
        }
    });
}

fn pill_button(ui: &mut egui::Ui, label: &str, active: bool, pal: Palette) -> egui::Response {
    let (fill, text_color) = if active {
        (pal.accent, pal.accent_ink)
    } else {
        (egui::Color32::TRANSPARENT, pal.ink_secondary)
    };
    ui.add(
        egui::Button::new(
            egui::RichText::new(label)
                .size(11.5)
                .strong()
                .color(text_color),
        )
        .fill(fill)
        .corner_radius(16.0)
        .min_size(egui::vec2(0.0, 26.0)),
    )
}

fn filter_chip(ui: &mut egui::Ui, label: &str, active: bool, pal: Palette) -> egui::Response {
    let (fill, color) = if active {
        (pal.accent_tint, pal.accent)
    } else {
        (pal.recessed, pal.ink_secondary)
    };
    ui.add(
        egui::Button::new(egui::RichText::new(label).size(11.0).color(color))
            .fill(fill)
            .corner_radius(14.0)
            .min_size(egui::vec2(0.0, 24.0)),
    )
}

fn pill_badge(ui: &mut egui::Ui, text: &str, fg: egui::Color32, bg: egui::Color32) {
    egui::Frame::new()
        .fill(bg)
        .corner_radius(12.0)
        .inner_margin(egui::Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(10.5).strong().color(fg));
        });
}

fn stat_card(ui: &mut egui::Ui, label: &str, value: &str, pal: Palette) {
    floating_card(pal, 14, 18).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            egui::RichText::new(label)
                .size(11.0)
                .strong()
                .color(pal.ink_muted),
        );
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new(value)
                .family(display_family())
                .size(26.0)
                .strong()
                .color(pal.ink_primary),
        );
    });
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
        None => String::new(),
    }
}
