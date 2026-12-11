//! Render window extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;
use crate::app::draw_window;
use crate::shell::intent::UiIntent;
use crate::state::ui_state::CoreUiState;
use egui::emath::vec2;
use notwig_ext_core::core_ui_state;
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiFont, UiTextStyle};
use teilbar::prelude::*;
use teilbar_ui::UiBuilder;

/// Draws the render window.
#[teilbar_ext_trait]
pub trait Render {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Point for the render window. At most one implementation; none means use the host default.
#[teilbar_ext_point(PACK, Render, count = 1)]
pub struct RenderEp;

/// Default host implementation of the render window.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreRender;

impl Render for CoreRender {
    async fn draw(
        &self,
        _cx: &ExtensionContext,
        mut ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        self.draw_pane(&mut ui);
        Ok(ui)
    }
}

/// Registers the render window point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(RenderEp);
    pack.adds(RenderEp, || CoreRender);
}

#[allow(clippy::unused_self, clippy::trivially_copy_pass_by_ref)]
impl CoreRender {
    fn draw_pane(&self, ui: &mut UiBuilder) {
        core_ui_state::<CoreUiState<'_>, _>(|state| {
            let theme = Theme::default();
            let screen = state.ctx.screen_rect();
            draw_window(
                ui,
                state,
                "render",
                "Render Mixdown",
                egui::Rect::from_min_size(
                    egui::pos2(screen.center().x - 260.0, screen.top() + 80.0),
                    vec2(520.0, 460.0),
                ),
                state.ui.render_open,
                |ui, state| {
                    use crate::shell::intent::{ExportBitDepth, ExportFormat};
                    if state
                        .ctx
                        .input(|input| input.key_pressed(egui::Key::Escape))
                    {
                        state.ui.render_open = false;
                        return;
                    }
                    ui.label_with_style(
                        "Format",
                        UiTextStyle {
                            font: UiFont::proportional(13.0),
                            color: theme.text,
                        },
                    );
                    let format_values = [
                        ExportFormat::Wav,
                        ExportFormat::Aiff,
                        ExportFormat::Flac,
                        ExportFormat::Mp3,
                        ExportFormat::Ogg,
                    ];
                    let format_labels = ["WAV", "AIFF", "FLAC", "MP3", "OGG Vorbis"];
                    let format_initial = format_values
                        .iter()
                        .position(|format| *format == state.ui.render_options.format)
                        .unwrap_or(0);
                    let (mut format_index, mut format_open) = state
                        .ui
                        .combo_states
                        .get("render.format")
                        .copied()
                        .unwrap_or((format_initial, false));
                    let mut formats = ui.row(6.0, Padding::ZERO);
                    let _ = teilbar_ui::widgets::combo_box_sized(
                        &mut formats,
                        "render.format",
                        &mut format_index,
                        &mut format_open,
                        &format_labels,
                        160.0,
                    );
                    ui.add(formats);
                    if format_index != format_initial {
                        state.ui.render_options.format = format_values[format_index.min(4)];
                        if state.ui.render_options.format == ExportFormat::Flac
                            && state.ui.render_options.bit_depth == ExportBitDepth::Float32
                        {
                            state.ui.render_options.bit_depth = ExportBitDepth::Int24;
                        }
                    }
                    state
                        .ui
                        .combo_states
                        .insert("render.format".to_owned(), (format_index, format_open));
                    let depths: &[(ExportBitDepth, &str)] = match state.ui.render_options.format {
                        ExportFormat::Wav | ExportFormat::Aiff => &[
                            (ExportBitDepth::Int16, "16-bit"),
                            (ExportBitDepth::Int24, "24-bit"),
                            (ExportBitDepth::Float32, "32-bit float"),
                        ],
                        ExportFormat::Flac => &[
                            (ExportBitDepth::Int16, "16-bit"),
                            (ExportBitDepth::Int24, "24-bit"),
                        ],
                        ExportFormat::Mp3 | ExportFormat::Ogg => &[],
                    };
                    if !depths.is_empty() {
                        let depth_labels: Vec<&str> =
                            depths.iter().map(|(_, label)| *label).collect();
                        let depth_initial = depths
                            .iter()
                            .position(|(depth, _)| *depth == state.ui.render_options.bit_depth)
                            .unwrap_or(0);
                        let (mut depth_index, mut depth_open) = state
                            .ui
                            .combo_states
                            .get("render.depth")
                            .copied()
                            .unwrap_or((depth_initial, false));
                        ui_scope!(ui.row(6.0, Padding::ZERO), {
                            let _ = teilbar_ui::widgets::combo_box_sized(
                                ui,
                                "render.depth",
                                &mut depth_index,
                                &mut depth_open,
                                &depth_labels,
                                140.0,
                            );
                        });
                        if depth_index != depth_initial {
                            state.ui.render_options.bit_depth =
                                depths[depth_index.min(depths.len() - 1)].0;
                        }
                        state
                            .ui
                            .combo_states
                            .insert("render.depth".to_owned(), (depth_index, depth_open));
                    }
                    for (id, label, value) in [
                        (
                            "render.dither",
                            "Dither",
                            &mut state.ui.render_options.dither,
                        ),
                        (
                            "render.normalize",
                            "Normalize",
                            &mut state.ui.render_options.normalize,
                        ),
                        (
                            "render.stems",
                            "Export stems",
                            &mut state.ui.render_options.stems,
                        ),
                    ] {
                        notwig_ui::widgets::checkbox(ui, id, label, value);
                    }
                    ui.separator();
                    ui.label_with_style(
                        "Range",
                        UiTextStyle {
                            font: UiFont::proportional(13.0),
                            color: theme.text,
                        },
                    );
                    let mut start = state.ui.render_start.as_f64();
                    let mut end = state.ui.render_end.as_f64();
                    let mut fields = ui.column(2.0, Padding::ZERO);
                    let mut start_row = fields.row(6.0, Padding::ZERO);
                    start_row.label_with_style(
                        "Start",
                        UiTextStyle {
                            font: UiFont::proportional(10.0),
                            color: theme.text_muted,
                        },
                    );
                    let start_response = notwig_ui::widgets::drag_value(
                        &mut start_row,
                        "render.start",
                        &mut start,
                        0.01,
                    );
                    fields.add(start_row);
                    let mut end_row = fields.row(6.0, Padding::ZERO);
                    end_row.label_with_style(
                        "End",
                        UiTextStyle {
                            font: UiFont::proportional(10.0),
                            color: theme.text_muted,
                        },
                    );
                    let end_response =
                        notwig_ui::widgets::drag_value(&mut end_row, "render.end", &mut end, 0.01);
                    fields.add(end_row);
                    ui.add(fields);
                    if start_response.dragged() || end_response.dragged() {
                        let start = start.max(0.0);
                        let end = end.max(start + 1.0 / 16.0);
                        state.ui.render_start = notwig_ext_core::beats_to_time(start);
                        state.ui.render_end = notwig_ext_core::beats_to_time(end);
                    }
                    let bar_length = state.doc.meta.bar_length();
                    let beat_length = state.doc.meta.beat_length();
                    ui.label_with_style(
                        format!(
                            "{} → {}",
                            notwig_ui::shell_widgets::format_beats(
                                state.ui.render_start,
                                bar_length,
                                beat_length
                            ),
                            notwig_ui::shell_widgets::format_beats(
                                state.ui.render_end,
                                bar_length,
                                beat_length
                            )
                        ),
                        UiTextStyle {
                            font: UiFont::proportional(11.0),
                            color: theme.text_muted,
                        },
                    );
                    if let Some(range) = state.doc.transport.loop_range
                        && ui
                            .button_with_id("render.copy-loop", "Copy loop range")
                            .pressed()
                    {
                        state.ui.render_start = range.start;
                        state.ui.render_end = range.end;
                    }
                    ui.separator();
                    ui_scope!(ui.row(8.0, Padding::ZERO), {
                        if state.ui.render_end > state.ui.render_start
                            && ui
                                .button_with_id("render.start-mixdown", "Render…")
                                .pressed()
                        {
                            let end = state
                                .ui
                                .render_end
                                .max(state.ui.render_start + notwig_core::TimeMus::new(1, 16));
                            state.ui.emit(UiIntent::RenderMixdownRange {
                                start: state.ui.render_start,
                                end,
                                options: state.ui.render_options,
                            });
                        }
                        if ui
                            .button_with_id("render.cancel", "Cancel render")
                            .pressed()
                        {
                            state.ui.emit(UiIntent::CancelRender);
                        }
                        if ui.button_with_id("render.close", "Close").pressed() {
                            state.ui.render_open = false;
                        }
                    });
                },
            );
        });
    }
}
