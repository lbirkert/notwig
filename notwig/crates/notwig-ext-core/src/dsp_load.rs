//! Dsp load window extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;
use crate::app::draw_window;
use crate::state::ui_state::CoreUiState;
use egui::emath::{Pos2, Rect, vec2};
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiColor, UiFont, UiTextStyle};
use teilbar::prelude::*;
use teilbar_ui::UiBuilder;

/// Draws the DSP load window.
#[teilbar_ext_trait]
pub trait DspLoad {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Point for the DSP load window. At most one implementation; none means use the host default.
#[teilbar_ext_point(PACK, DspLoad, count = 1)]
pub struct DspLoadEp;

/// Default host implementation of the DSP load window.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreDspLoad;

impl DspLoad for CoreDspLoad {
    async fn draw(
        &self,
        cx: &ExtensionContext,
        mut ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        let mut app_data = cx.extension(crate::AppStateEp).get().await?;
        let host = cx
            .state::<crate::HostUiContext>()
            .ok_or_else(|| crate::ExtensionError::new("host UI context missing"))?;
        let result = host
            .with_frame(|frame| -> Result<_, crate::ExtensionError> {
                let mut state = crate::state::CoreUiState {
                    ui: &mut app_data,
                    doc: &frame.doc,
                    runtime: &frame.runtime,
                    ctx: &frame.ctx,
                };
                self.draw_pane(&mut ui, &mut state);
                Ok(ui)
            })
            .ok_or_else(|| crate::ExtensionError::new("host UI frame missing"))??;
        cx.extension(crate::AppStateEp).set(app_data).await?;
        Ok(result)
    }
}

/// Registers the DSP load window point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(DspLoadEp);
    pack.adds(DspLoadEp, || CoreDspLoad);
}

#[allow(clippy::unused_self, clippy::trivially_copy_pass_by_ref)]
impl CoreDspLoad {
    fn draw_pane(&self, ui: &mut UiBuilder, state: &mut CoreUiState<'_>) {
        let theme = Theme::default();
        let screen = state.ctx.screen_rect();
        draw_window(
            ui,
            state,
            "dsp",
            "DSP Load",
            egui::Rect::from_min_size(
                egui::pos2(screen.center().x - 450.0, screen.top() + 80.0),
                vec2(900.0, 450.0),
            ),
            state.ui.dsp_open,
            |ui, state| {
                if state
                    .ctx
                    .input(|input| input.key_pressed(egui::Key::Escape))
                {
                    state.ui.dsp_open = false;
                    return;
                }
                let dsp = &state.runtime.dsp;
                let chart_width = ui.available_size().x.max(200.0);
                let chart_height = (ui.available_size().y - 210.0).clamp(120.0, 260.0);
                let mut chart = ui.stack(Padding::ZERO);
                chart.paint_rect_filled(
                    Rect::from_min_size(Pos2::ZERO, vec2(chart_width, chart_height)),
                    UiColor::rgb(7, 8, 11),
                    2.0,
                );
                for percent in [25.0_f32, 50.0, 75.0, 100.0] {
                    let y = chart_height - chart_height * percent / 100.0;
                    chart.paint_line(
                        vec![Pos2::new(0.0, y), Pos2::new(chart_width, y)],
                        UiColor::rgb(20, 22, 28),
                        1.0,
                        vec2(chart_width, chart_height),
                    );
                }
                let count = dsp.history.len().min(200);
                if count > 0 {
                    let slot = chart_width / 200.0;
                    let bar_width = (slot * 0.72).max(1.0);
                    let start = dsp.history.len() - count;
                    for (index, value) in dsp.history[start..].iter().enumerate() {
                        let right = chart_width
                            - (count - 1 - index) as f32 * slot
                            - (slot - bar_width) * 0.5;
                        let height = chart_height * (value / 100.0).clamp(0.0, 1.0);
                        if height < 0.5 {
                            continue;
                        }
                        chart.paint_rect_filled(
                            Rect::from_min_max(
                                Pos2::new(right - bar_width, chart_height - height),
                                Pos2::new(right, chart_height - 1.0),
                            ),
                            UiColor::rgb(80, 145, 230),
                            0.0,
                        );
                    }
                }
                chart.set_min_size(vec2(chart_width, chart_height));
                ui.add(chart);
                ui.separator();
                let info_rows = [
                    ("Block", format!("{} samples", dsp.block_size)),
                    ("Samplerate", format!("{} Hz", dsp.sample_rate)),
                    ("Deadline", format!("{:.3} ms", dsp.deadline_ms)),
                    ("Load (AVG)", format!("{:.3} ms", dsp.load_avg_ms)),
                    ("Load (MAX)", format!("{:.3} ms", dsp.load_max_ms)),
                    (
                        "Period jitter",
                        format!("{:.2} %", dsp.period_jitter_percent),
                    ),
                    (
                        "Audio input latency",
                        format!("{} samples", dsp.input_latency_samples),
                    ),
                    (
                        "Audio output latency",
                        format!("{} samples", dsp.output_latency_samples),
                    ),
                    ("Timing", dsp.timing.clone()),
                ];
                ui_scope!(ui.column(4.0, Padding::ZERO), {
                    for row in info_rows.chunks(3) {
                        ui_scope!(ui.row(4.0, Padding::ZERO), {
                            for (label, value) in row {
                                ui_scope!(ui.stack(Padding::same(6.0)), {
                                    let size = vec2(180.0, 40.0);
                                    ui.paint_rect(
                                        Rect::from_min_size(Pos2::ZERO, size),
                                        Some(theme.panel),
                                        Some((theme.grid, 1.0)),
                                        3.0,
                                    );
                                    ui.label_with_style(
                                        (*label).to_owned(),
                                        UiTextStyle {
                                            font: UiFont::proportional(10.0),
                                            color: theme.text_muted,
                                        },
                                    );
                                    ui.label_with_style(
                                        value.clone(),
                                        UiTextStyle {
                                            font: UiFont::proportional(12.0),
                                            color: theme.text,
                                        },
                                    );
                                    ui.set_min_size(size);
                                });
                            }
                        });
                    }
                });
                if ui.button_with_id("dsp.close", "Close").pressed() {
                    state.ui.dsp_open = false;
                }
            },
        );
    }
}
