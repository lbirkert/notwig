//! Top toolbar extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;
use crate::app::TOP_BAR_HEIGHT;
use crate::shell::intent::UiIntent;
use crate::state::{
    AppRenderState, AppShellState, EngineView, MetersView, ProjectRuntimeView, TransportView,
};
use egui::emath::{Pos2, Rect, vec2};
use notwig_core::ProjectDoc;
use notwig_ui::shell_widgets::icons::Icon;
use notwig_ui::ui_layout::{Padding, UiColor, UiFont, UiFontFamily, UiTextStyle};
use teilbar::prelude::*;
use teilbar_ui::UiBuilder;

/// Draws the top toolbar.
#[teilbar_ext_trait]
pub trait TopBar {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Point for the top toolbar. At most one implementation; none means use the host default.
#[teilbar_ext_point(PACK, TopBar, count = 1)]
pub struct TopBarEp;

/// Core implementation: draws the top bar directly.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreTopBar;

impl TopBar for CoreTopBar {
    async fn draw(
        &self,
        cx: &ExtensionContext,
        mut ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        let doc = crate::state::read::<notwig_core::ProjectDoc>(cx);
        let transport = crate::state::read::<crate::state::TransportView>(cx);
        let engine = crate::state::read::<crate::state::EngineView>(cx);
        let meters = crate::state::read::<crate::state::MetersView>(cx);
        let project = crate::state::read::<crate::state::ProjectRuntimeView>(cx);
        let mut shell = crate::state::take::<crate::state::AppShellState>(cx);
        let mut render = crate::state::take::<crate::state::AppRenderState>(cx);
        self.draw_pane(
            &mut ui,
            &mut shell,
            &mut render,
            &doc,
            &transport,
            &engine,
            &meters,
            &project,
        );
        crate::state::store(cx, shell);
        crate::state::store(cx, render);
        Ok(ui)
    }
}

/// Registers the top bar point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(TopBarEp);
    pack.adds(TopBarEp, || CoreTopBar);
}

use crate::draw_helpers::{
    blue, color32, cpu_widget, file_menu, icon_button, position_text, top_icon_button,
    vertical_separator,
};

#[allow(clippy::unused_self, clippy::trivially_copy_pass_by_ref)]
impl CoreTopBar {
    fn draw_pane(
        &self,
        ui: &mut UiBuilder,
        state: &mut AppShellState,
        render: &mut AppRenderState,
        doc: &ProjectDoc,
        transport: &TransportView,
        engine: &EngineView,
        meters: &MetersView,
        project: &ProjectRuntimeView,
    ) {
        let width = ui.available_size().x;

        let size = vec2(width, TOP_BAR_HEIGHT);
        let mut bar = ui.stack(Padding::ZERO);
        bar.set_clip_rect(Rect::from_min_size(Pos2::ZERO, size));
        bar.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, size),
            color32(crate::shell::theme::PANEL_LIGHT),
            0.0,
        );
        let mut row = bar.row(4.0, Padding::symmetric(8.0, 2.0));
        row.set_clip_rect(Rect::from_min_size(Pos2::ZERO, size));

        let mut file = row.stack(Padding::ZERO);
        let file_size = vec2(64.0, 24.0);
        file.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, file_size),
            color32(crate::shell::theme::PANEL),
            2.0,
        );
        file.paint_rect_stroke(
            Rect::from_min_size(Pos2::ZERO, file_size),
            color32(crate::shell::theme::GRID),
            1.0,
            2.0,
        );
        file.set_min_size(file_size);
        let file_response = row.add_with_response(file, "top.file");
        let mut file_label = row.stack(Padding::ZERO);
        file_label.label_centered(
            "FILE",
            UiTextStyle {
                font: UiFont {
                    size: 10.0,
                    family: UiFontFamily::Monospace,
                },
                color: UiColor::WHITE,
            },
            file_response.rect.size(),
        );
        row.overlay(file_label, file_response.rect);
        if file_response.pressed() {
            state.top_file_open = !state.top_file_open;
        }
        row.spacer(vec2(16.0, 0.0));

        let playing = doc.transport.playing || transport.playing;
        let play = top_icon_button(
            &mut row,
            "top.play",
            if playing { Icon::Pause } else { Icon::Play },
            playing,
        );
        if play.hovered() {
            notwig_ui::widgets::tooltip(&mut row, &play, if playing { "Pause" } else { "Play" });
        }
        if play.pressed() {
            state.emit(if playing {
                UiIntent::Pause
            } else {
                UiIntent::Play
            });
        }
        let stop = top_icon_button(&mut row, "top.stop", Icon::Stop, false);
        if stop.hovered() {
            notwig_ui::widgets::tooltip(&mut row, &stop, "Stop");
        }
        if stop.pressed() {
            state.emit(UiIntent::Stop);
        }
        let record = top_icon_button(
            &mut row,
            "top.record",
            Icon::Record,
            doc.transport.recording,
        );
        if record.hovered() {
            notwig_ui::widgets::tooltip(&mut row, &record, "Record");
        }
        if record.pressed() {
            state.emit(UiIntent::ToggleRecord);
        }
        if doc.transport.recording {
            row.paint_rect_at(
                Pos2::ZERO,
                record.rect,
                Some(UiColor::rgba(255, 122, 92, 70)),
                None,
                3.0,
            );
        }
        let loop_button = icon_button(&mut row, "top.loop", Icon::Loop, doc.transport.loop_enabled);
        if loop_button.hovered() {
            notwig_ui::widgets::tooltip(&mut row, &loop_button, "Loop");
        }
        if loop_button.pressed() {
            state.emit(UiIntent::ToggleLoop);
        }
        let metronome = top_icon_button(
            &mut row,
            "top.metronome",
            Icon::Metronome,
            doc.transport.metronome_enabled,
        );
        if metronome.hovered() {
            notwig_ui::widgets::tooltip(&mut row, &metronome, "Metronome");
        }
        if metronome.pressed() {
            state.emit(UiIntent::ToggleMetronome);
        }

        let left_used = 8.0 + 64.0 + 4.0 + 5.0 * 30.0 + 8.0;
        let engine_gap = (width * 0.5 - 226.0 - left_used).max(8.0);
        row.spacer(vec2(engine_gap, 0.0));
        let engine_size = vec2(400.0, 30.0);
        let mut engine_panel = row.stack(Padding::ZERO);
        engine_panel.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, engine_size),
            color32(egui::Color32::from_rgb(16, 17, 21)),
            4.0,
        );
        ui_scope!(engine_panel.row(6.0, Padding::symmetric(8.0, 2.0)), {
            let row = &mut *engine_panel;
            if cpu_widget(row, engine.cpu_load.unwrap_or_default()).pressed() {
                state.dsp_open = true;
            }
            row.spacer(vec2(10.0, 0.0));
            let mut tempo = doc.meta.tempo_bpm;
            let tempo_response = notwig_ui::widgets::drag_value(row, "top.tempo", &mut tempo, 0.1);
            if tempo_response.dragged() {
                state.emit(UiIntent::SetTempo(tempo));
            }
            row.spacer(vec2(25.0, 0.0));
            let mut numerator = f64::from(doc.meta.time_sig_num);
            let numerator_response =
                notwig_ui::widgets::drag_value(row, "top.numerator", &mut numerator, 0.05);
            if numerator_response.dragged() {
                let denominator = doc.meta.time_sig_den;
                state.emit(UiIntent::SetTimeSignature {
                    numerator: (numerator.round() as u8).clamp(1, 32),
                    denominator,
                });
            }
            row.label_with_style(
                "/",
                UiTextStyle {
                    font: UiFont::monospace(11.0),
                    color: color32(crate::shell::theme::TEXT_MUTED),
                },
            );
            row.spacer(vec2(36.0, 0.0));
            let denominator_values = [1u8, 2, 4, 8, 16, 32];
            let denominator_labels = ["1", "2", "4", "8", "16", "32"];
            let denominator_initial = denominator_values
                .iter()
                .position(|value| *value == doc.meta.time_sig_den)
                .unwrap_or(2);
            let (mut denominator_index, mut denominator_open) = state
                .combo_states
                .get("top.denominator")
                .copied()
                .unwrap_or((denominator_initial, false));
            let _ = teilbar_ui::widgets::combo_box_sized(
                row,
                "top.denominator",
                &mut denominator_index,
                &mut denominator_open,
                &denominator_labels,
                32.0,
            );
            if denominator_index != denominator_initial {
                let numerator = doc.meta.time_sig_num;
                state.emit(UiIntent::SetTimeSignature {
                    numerator,
                    denominator: denominator_values[denominator_index.min(5)],
                });
            }
            state.combo_states.insert(
                "top.denominator".to_owned(),
                (denominator_index, denominator_open),
            );
            vertical_separator(row, 16.0);
            ui_scope!(row.column(0.0, Padding::ZERO), {
                let readout_style = UiTextStyle {
                    font: UiFont::monospace(11.0),
                    color: blue(),
                };
                row.label_with_style(
                    crate::shell::format_beats(
                        transport.playhead,
                        doc.meta.bar_length(),
                        doc.meta.beat_length(),
                    ),
                    readout_style.clone(),
                );
                row.label_with_style(
                    position_text(transport.playhead, doc.meta.tempo_bpm),
                    readout_style,
                );
            });
            vertical_separator(row, 16.0);
            master_meter(row, doc, meters);
        });
        engine_panel.set_min_size(engine_size);
        let engine_response = row.add_with_response(engine_panel, "top.engine");
        if engine_response.secondary_clicked() {
            state.engine_menu_open = true;
        }
        let mut engine_menu_open = state.engine_menu_open;
        let mut close_engine_menu = false;
        notwig_ui::widgets::popup(
            ui,
            "top.engine.menu",
            engine_response.rect,
            &mut engine_menu_open,
            180.0,
            |menu| {
                if menu
                    .button_with_id("top.engine.stop", "Stop playback")
                    .pressed()
                {
                    state.emit(UiIntent::Stop);
                    close_engine_menu = true;
                }
                if engine.engine_stopped {
                    if menu
                        .button_with_id("top.engine.start", "Start audio engine")
                        .pressed()
                    {
                        state.emit(UiIntent::RestartAudioEngine);
                        close_engine_menu = true;
                    }
                } else {
                    if menu
                        .button_with_id("top.engine.stop_engine", "Stop audio engine")
                        .pressed()
                    {
                        state.emit(UiIntent::StopAudioEngine);
                        close_engine_menu = true;
                    }
                    if menu
                        .button_with_id("top.engine.restart", "Restart audio engine")
                        .pressed()
                    {
                        state.emit(UiIntent::RestartAudioEngine);
                        close_engine_menu = true;
                    }
                }
                if menu
                    .button_with_id("top.engine.settings", "Audio settings…")
                    .pressed()
                {
                    state.open_settings();
                    close_engine_menu = true;
                }
            },
        );
        if close_engine_menu {
            engine_menu_open = false;
        }
        state.engine_menu_open = engine_menu_open;
        bar.add(row);
        bar.set_min_size(size);
        ui.add(bar);

        if state.top_file_open {
            if ui.input().key_escape {
                state.top_file_open = false;
            } else {
                file_menu(ui, state, render, doc, project, file_response.rect);
            }
        }
    }
}

fn master_meter(ui: &mut UiBuilder, doc: &ProjectDoc, meters: &MetersView) {
    let meter = doc
        .master_track()
        .and_then(|id| meters.meters.get(&id))
        .copied()
        .unwrap_or_default();
    let size = vec2(14.0, 24.0);
    let gap = 2.0;
    let bar_width = ((size.x - gap) * 0.5).max(1.0);
    let mut meter_ui = ui.stack(Padding::ZERO);
    for (index, peak) in [meter.peak_l, meter.peak_r].into_iter().enumerate() {
        let x = index as f32 * (bar_width + gap);
        let bar = Rect::from_min_size(Pos2::new(x, 0.0), vec2(bar_width, size.y));
        meter_ui.paint_rect_filled(bar, UiColor::rgb(13, 14, 17), 1.0);
        let db = 20.0 * peak.max(1e-6).log10();
        let level = ((db + 60.0) / 60.0).clamp(0.0, 1.0);
        let top = bar.bottom() - bar.height() * level;
        let visible = Rect::from_min_max(Pos2::new(x, top), Pos2::new(x + bar_width, bar.bottom()));
        for (segment, color) in [
            (
                Rect::from_min_max(
                    Pos2::new(x, bar.top() + bar.height() * 0.25),
                    Pos2::new(x + bar_width, bar.bottom()),
                ),
                UiColor::rgb(91, 196, 88),
            ),
            (
                Rect::from_min_max(
                    Pos2::new(x, bar.top() + bar.height() * 0.08),
                    Pos2::new(x + bar_width, bar.top() + bar.height() * 0.25),
                ),
                UiColor::rgb(218, 165, 61),
            ),
            (
                Rect::from_min_max(
                    Pos2::new(x, bar.top()),
                    Pos2::new(x + bar_width, bar.top() + bar.height() * 0.08),
                ),
                UiColor::rgb(224, 80, 66),
            ),
        ] {
            let clipped = segment.intersect(visible);
            if clipped.height() > 0.0 {
                meter_ui.paint_rect_filled(clipped, color, 0.0);
            }
        }
    }
    meter_ui.set_min_size(size);
    ui.add(meter_ui);
}
