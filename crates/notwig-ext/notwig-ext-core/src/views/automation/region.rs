//! Builder-based automation editor panel.

use egui::emath::{Pos2, Rect, vec2};
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiFont, UiTextStyle};

use crate::regions::AutomationEditorRegion;
use crate::ui_state::CoreUiState;
use notwig_ext_api::{ExtensionError, Task, UiBuilder};

const PANEL_HEIGHT: f32 = 200.0;

/// Automation editor drawn with `UiBuilder`.
#[derive(Clone, Copy, Default)]
pub struct BuilderAutomationEditorRegion;

impl AutomationEditorRegion for BuilderAutomationEditorRegion {
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        mut ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>> {
        let Some(editor) = state.ui.automation_editor.as_ref() else {
            return Task::ready(Ok(ui));
        };
        let theme = Theme::default();
        let width = ui.available_size().x.max(1.0);
        let size = vec2(width, PANEL_HEIGHT);
        let mut panel = ui.stack(Padding::ZERO);
        panel.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, size),
            theme.panel_light,
            0.0,
        );
        let mut column = panel.column(6.0, Padding::same(10.0));
        column.label_with_style(
            format!("Automation · {:?}", editor.lane_id),
            UiTextStyle {
                font: UiFont::proportional(15.0),
                color: theme.text,
            },
        );
        column.label_with_style(
            format!(
                "{} point(s) · {} selected",
                editor.curve.len(),
                editor.selected.len()
            ),
            UiTextStyle {
                font: UiFont::proportional(11.0),
                color: theme.text_muted,
            },
        );

        let curve_rect = Rect::from_min_size(
            Pos2::new(ui.min_rect().min.x + 10.0, ui.min_rect().min.y + 64.0),
            vec2((width - 20.0).max(1.0), 100.0),
        );
        let mut curve_ui = ui.child_at(curve_rect);
        curve_ui.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, curve_rect.size()),
            theme.panel,
            0.0,
        );
        let points = editor.curve.points();
        if !points.is_empty() {
            let min_time = points
                .iter()
                .map(|point| point.time.as_f64())
                .fold(f64::INFINITY, f64::min);
            let max_time = points
                .iter()
                .map(|point| point.time.as_f64())
                .fold(f64::NEG_INFINITY, f64::max);
            let min_value = points
                .iter()
                .map(|point| point.value)
                .fold(f64::INFINITY, f64::min);
            let max_value = points
                .iter()
                .map(|point| point.value)
                .fold(f64::NEG_INFINITY, f64::max);
            let time_span = (max_time - min_time).max(f64::EPSILON);
            let value_span = (max_value - min_value).max(f64::EPSILON);
            let line_points = points
                .iter()
                .map(|point| {
                    Pos2::new(
                        ((point.time.as_f64() - min_time) / time_span) as f32 * curve_rect.width(),
                        (1.0 - (point.value - min_value) / value_span) as f32 * curve_rect.height(),
                    )
                })
                .collect();
            curve_ui.paint_line(line_points, theme.accent, 1.5, curve_rect.size());
        }
        ui.overlay(curve_ui, curve_rect);
        panel.add(column);
        panel.set_min_size(size);
        ui.add(panel);
        Task::ready(Ok(ui))
    }
}
