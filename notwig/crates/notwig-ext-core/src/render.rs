//! Render window extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;
use crate::app::{WindowRects, draw_window};
use crate::shell::intent::UiIntent;
use crate::state::{AppRenderState, AppShellState};
use egui::emath::vec2;
use notwig_core::ProjectDoc;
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
        cx: &ExtensionContext,
        mut ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        let doc = crate::state::read::<notwig_core::ProjectDoc>(cx);
        let mut state = RenderUi {
            shell: crate::state::take::<crate::state::AppShellState>(cx),
            render: crate::state::take::<crate::state::AppRenderState>(cx),
        };
        self.draw_pane(&mut ui, &mut state, &doc);
        crate::state::store(cx, state.shell);
        crate::state::store(cx, state.render);
        Ok(ui)
    }
}

/// Registers the render window point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(RenderEp);
    pack.adds(RenderEp, || CoreRender);
}

#[allow(clippy::unused_self, clippy::trivially_copy_pass_by_ref)]
struct RenderUi {
    shell: AppShellState,
    render: AppRenderState,
}

impl WindowRects for RenderUi {
    fn window_rects_mut(&mut self) -> &mut std::collections::BTreeMap<String, egui::Rect> {
        &mut self.shell.window_rects
    }
}

impl RenderUi {
    fn emit(&mut self, intent: UiIntent) {
        self.shell.emit(intent);
    }
}

#[allow(clippy::unused_self, clippy::trivially_copy_pass_by_ref)]
impl CoreRender {
    fn draw_pane(&self, ui: &mut UiBuilder, state: &mut RenderUi, doc: &ProjectDoc) {
        let theme = Theme::default();
        let screen = ui.clip_rect();
        let closed = draw_window(
            ui,
            state,
            "render",
            "Render Mixdown",
            egui::Rect::from_min_size(
                egui::pos2(screen.center().x - 260.0, screen.top() + 80.0),
                vec2(520.0, 460.0),
            ),
            state.shell.render_open,
            |ui, state| {
                use crate::shell::intent::{ExportBitDepth, ExportFormat};
                if ui.input().key_escape {
                    state.shell.render_open = false;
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
                    .position(|format| *format == state.render.render_options.format)
                    .unwrap_or(0);
                let (mut format_index, mut format_open) = state
                    .shell
                    .combo_states
                    .get("render.format")
                    .copied()
                    .unwrap_or((format_initial, false));
                let mut formats = ui.row(6.0, Padding::ZERO);
                formats.label_with_style(
                    "File format",
                    UiTextStyle {
                        font: UiFont::proportional(12.0),
                        color: theme.text_muted,
                    },
                );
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
                    state.render.render_options.format = format_values[format_index.min(4)];
                    if state.render.render_options.format == ExportFormat::Flac
                        && state.render.render_options.bit_depth == ExportBitDepth::Float32
                    {
                        state.render.render_options.bit_depth = ExportBitDepth::Int24;
                    }
                }
                state
                    .shell
                    .combo_states
                    .insert("render.format".to_owned(), (format_index, format_open));
                let depths: &[(ExportBitDepth, &str)] = match state.render.render_options.format {
                    ExportFormat::Wav => &[
                        (ExportBitDepth::Int16, "16-bit PCM"),
                        (ExportBitDepth::Int24, "24-bit PCM"),
                        (ExportBitDepth::Float32, "32-bit float"),
                    ],
                    ExportFormat::Aiff => &[
                        (ExportBitDepth::Int16, "16-bit PCM"),
                        (ExportBitDepth::Int24, "24-bit PCM"),
                        (ExportBitDepth::Float32, "32-bit PCM"),
                    ],
                    ExportFormat::Flac => &[
                        (ExportBitDepth::Int16, "16-bit PCM"),
                        (ExportBitDepth::Int24, "24-bit PCM"),
                    ],
                    ExportFormat::Mp3 | ExportFormat::Ogg => &[],
                };
                if !depths.is_empty() {
                    let depth_labels: Vec<&str> = depths.iter().map(|(_, label)| *label).collect();
                    let depth_initial = depths
                        .iter()
                        .position(|(depth, _)| *depth == state.render.render_options.bit_depth)
                        .unwrap_or(0);
                    let (mut depth_index, mut depth_open) = state
                        .shell
                        .combo_states
                        .get("render.depth")
                        .copied()
                        .unwrap_or((depth_initial, false));
                    ui_scope!(ui.row(6.0, Padding::ZERO), {
                        ui.label_with_style(
                            "Bit depth",
                            UiTextStyle {
                                font: UiFont::proportional(12.0),
                                color: theme.text_muted,
                            },
                        );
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
                        state.render.render_options.bit_depth =
                            depths[depth_index.min(depths.len() - 1)].0;
                    }
                    state
                        .shell
                        .combo_states
                        .insert("render.depth".to_owned(), (depth_index, depth_open));
                }
                let options = &mut state.render.render_options;
                for (id, label, value) in [
                    ("render.dither", "Dither", &mut options.dither),
                    ("render.normalize", "Normalize", &mut options.normalize),
                    ("render.stems", "Export stems", &mut options.stems),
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
                let mut start = state.render.render_start.as_f64();
                let mut end = state.render.render_end.as_f64();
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
                    state.render.render_start = notwig_ext_core::beats_to_time(start);
                    state.render.render_end = notwig_ext_core::beats_to_time(end);
                }
                let bar_length = doc.meta.bar_length();
                let beat_length = doc.meta.beat_length();
                ui.label_with_style(
                    format!(
                        "{} → {}",
                        notwig_ui::shell_widgets::format_beats(
                            state.render.render_start,
                            bar_length,
                            beat_length
                        ),
                        notwig_ui::shell_widgets::format_beats(
                            state.render.render_end,
                            bar_length,
                            beat_length
                        )
                    ),
                    UiTextStyle {
                        font: UiFont::proportional(11.0),
                        color: theme.text_muted,
                    },
                );
                if let Some(range) = doc.transport.loop_range
                    && ui
                        .button_with_id("render.copy-loop", "Copy loop range")
                        .pressed()
                {
                    state.render.render_start = range.start;
                    state.render.render_end = range.end;
                }
                ui.separator();
                ui_scope!(ui.row(8.0, Padding::ZERO), {
                    if state.render.render_end > state.render.render_start
                        && ui
                            .button_with_id("render.start-mixdown", "Render…")
                            .pressed()
                    {
                        let start = state.render.render_start;
                        let end = state
                            .render
                            .render_end
                            .max(start + notwig_core::TimeMus::new(1, 16));
                        let options = state.render.render_options;
                        state.emit(UiIntent::RenderMixdownRange {
                            start,
                            end,
                            options,
                        });
                    }
                    if ui
                        .button_with_id("render.cancel", "Cancel render")
                        .pressed()
                    {
                        state.emit(UiIntent::CancelRender);
                    }
                });
            },
        );
        if closed {
            state.shell.render_open = false;
        }
    }
}
