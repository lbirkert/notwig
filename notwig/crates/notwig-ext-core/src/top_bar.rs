//! Top toolbar extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;
use crate::app::TOP_BAR_HEIGHT;
use crate::shell::intent::UiIntent;
use crate::state::ui_state::CoreUiState;
use egui::emath::{Pos2, Rect, vec2};
use notwig_ext_core::core_ui_state;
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
        _cx: &ExtensionContext,
        mut ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        self.draw_pane(&mut ui);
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
    fn draw_pane(&self, ui: &mut UiBuilder) {
        core_ui_state::<CoreUiState<'_>, _>(|state| {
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
            let label_rect =
                Rect::from_min_size(file_response.rect.min + vec2(0.0, 12.0), vec2(64.0, 10.0));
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
                label_rect.size(),
            );
            row.overlay(file_label, label_rect);
            if file_response.pressed() {
                state.ui.top_file_open = !state.ui.top_file_open;
            }
            row.spacer(vec2(16.0, 0.0));

            let playing = state.runtime.playing;
            let play = top_icon_button(
                &mut row,
                "top.play",
                if playing { Icon::Pause } else { Icon::Play },
                playing,
            );
            if play.hovered() {
                notwig_ui::widgets::tooltip(
                    &mut row,
                    &play,
                    if playing { "Pause" } else { "Play" },
                );
            }
            if play.pressed() {
                state.ui.emit(if playing {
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
                state.ui.emit(UiIntent::Stop);
            }
            let record = top_icon_button(
                &mut row,
                "top.record",
                Icon::Record,
                state.doc.transport.recording,
            );
            if record.hovered() {
                notwig_ui::widgets::tooltip(&mut row, &record, "Record");
            }
            if record.pressed() {
                state.ui.emit(UiIntent::ToggleRecord);
            }
            if state.doc.transport.recording {
                row.paint_rect_at(
                    Pos2::ZERO,
                    record.rect,
                    Some(UiColor::rgba(255, 122, 92, 70)),
                    None,
                    3.0,
                );
            }
            let loop_button = icon_button(
                &mut row,
                "top.loop",
                Icon::Loop,
                state.doc.transport.loop_enabled,
            );
            if loop_button.hovered() {
                notwig_ui::widgets::tooltip(&mut row, &loop_button, "Loop");
            }
            if loop_button.pressed() {
                state.ui.emit(UiIntent::ToggleLoop);
            }
            let metronome = top_icon_button(
                &mut row,
                "top.metronome",
                Icon::Metronome,
                state.doc.transport.metronome_enabled,
            );
            if metronome.hovered() {
                notwig_ui::widgets::tooltip(&mut row, &metronome, "Metronome");
            }
            if metronome.pressed() {
                state.ui.emit(UiIntent::ToggleMetronome);
            }

            let left_used = 8.0 + 64.0 + 4.0 + 5.0 * 30.0 + 8.0;
            let engine_gap = (width * 0.5 - 226.0 - left_used).max(8.0);
            row.spacer(vec2(engine_gap, 0.0));
            ui_scope!(row.stack(Padding::ZERO), {
                let engine_size = vec2(400.0, 30.0);
                row.paint_rect_filled(
                    Rect::from_min_size(Pos2::ZERO, engine_size),
                    color32(egui::Color32::from_rgb(16, 17, 21)),
                    4.0,
                );
                ui_scope!(row.row(6.0, Padding::symmetric(8.0, 2.0)), {
                    if cpu_widget(row, state.runtime.cpu_load.unwrap_or_default()).pressed() {
                        state.ui.dsp_open = true;
                    }
                    row.spacer(vec2(10.0, 0.0));
                    let mut tempo = state.doc.meta.tempo_bpm;
                    let tempo_response =
                        notwig_ui::widgets::drag_value(row, "top.tempo", &mut tempo, 0.1);
                    if tempo_response.dragged() {
                        state.ui.emit(UiIntent::SetTempo(tempo));
                    }
                    row.spacer(vec2(25.0, 0.0));
                    let mut numerator = f64::from(state.doc.meta.time_sig_num);
                    let numerator_response =
                        notwig_ui::widgets::drag_value(row, "top.numerator", &mut numerator, 0.05);
                    if numerator_response.dragged() {
                        state.ui.emit(UiIntent::SetTimeSignature {
                            numerator: (numerator.round() as u8).clamp(1, 32),
                            denominator: state.doc.meta.time_sig_den,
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
                        .position(|value| *value == state.doc.meta.time_sig_den)
                        .unwrap_or(2);
                    let (mut denominator_index, mut denominator_open) = state
                        .ui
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
                        state.ui.emit(UiIntent::SetTimeSignature {
                            numerator: state.doc.meta.time_sig_num,
                            denominator: denominator_values[denominator_index.min(5)],
                        });
                    }
                    state.ui.combo_states.insert(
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
                                state.runtime.playhead,
                                state.doc.meta.bar_length(),
                                state.doc.meta.beat_length(),
                            ),
                            readout_style.clone(),
                        );
                        row.label_with_style(
                            position_text(state.runtime.playhead, state.doc.meta.tempo_bpm),
                            readout_style,
                        );
                    });
                    vertical_separator(row, 16.0);
                });
                row.set_min_size(engine_size);
            });
            bar.add(row);
            bar.set_min_size(size);
            ui.add(bar);

            if state.ui.top_file_open {
                if ui.input().key_escape {
                    state.ui.top_file_open = false;
                } else {
                    file_menu(ui, state, file_response.rect);
                }
            }
        });
    }
}
