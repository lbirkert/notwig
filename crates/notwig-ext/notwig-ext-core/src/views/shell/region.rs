//! Builder-based shell region.

use egui::emath::{Pos2, Rect, vec2};
use notwig_ext_api::{ExtensionError, Task, UiBuilder};
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiColor, UiFont, UiFontFamily, UiTextStyle};

use crate::regions::ShellRegion;
use crate::state::OpenedEditor;
use crate::ui_state::CoreUiState;
use crate::{Icon, NotwigUi};

/// Guest-leaf key for the un-migrated application body.
pub const BODY_LEAF: &str = "notwig.core.body";

const APP_BAR_HEIGHT: f32 = 28.0;

/// Shell region that draws the builder chrome and hosts the legacy body leaf.
#[derive(Clone, Copy, Default)]
pub struct BuilderShellRegion;

impl ShellRegion for BuilderShellRegion {
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        mut ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>> {
        let available = ui.available_size();
        app_bar(&mut ui, state, available.x);
        ui.guest_egui(
            BODY_LEAF,
            vec2(available.x, (available.y - APP_BAR_HEIGHT - 40.0).max(0.0)),
        );
        status_bar(&mut ui, state, available.x);
        Task::ready(Ok(ui))
    }
}

fn icon_style(theme: Theme, selected: bool) -> UiTextStyle {
    UiTextStyle {
        font: UiFont {
            size: 15.0,
            family: UiFontFamily::Name("Lucide".into()),
        },
        color: if selected {
            theme.accent
        } else {
            theme.text_muted
        },
    }
}

fn icon_button(ui: &mut UiBuilder, id: &str, icon: Icon, selected: bool) -> notwig_ui::Response {
    let theme = Theme::default();
    let size = vec2(24.0, 24.0);
    let mut stack = ui.stack(Padding::ZERO);
    if selected {
        stack.rect_filled(Rect::from_min_size(Pos2::ZERO, size), theme.accent_dim, 3.0);
    }
    stack.label_with_style(icon.glyph().to_string(), icon_style(theme, selected));
    ui.add_with_response(stack, id)
}

fn action_button(ui: &mut UiBuilder, id: &str, text: &str) -> notwig_ui::Response {
    let theme = Theme::default();
    let mut child = ui.child();
    child.label_with_style(
        text,
        UiTextStyle {
            font: UiFont::proportional(13.0),
            color: theme.text_muted,
        },
    );
    ui.add_with_response(child, id)
}

fn status_bar(ui: &mut UiBuilder, state: &mut CoreUiState<'_>, width: f32) {
    let theme = Theme::default();
    let size = vec2(width, 40.0);
    let mut bar = ui.stack(Padding::ZERO);
    bar.rect_filled(
        Rect::from_min_size(Pos2::ZERO, size),
        theme.panel_light,
        0.0,
    );
    let mut row = bar.row(6.0, Padding::symmetric(8.0, 8.0));

    if icon_button(&mut row, "status.info", Icon::Info, state.ui.show_info).pressed() {
        state.ui.show_info = !state.ui.show_info;
    }
    row.separator();
    let device_open = state.ui.currently_opened == Some(OpenedEditor::DeviceEditor);
    if icon_button(&mut row, "status.device", Icon::Sliders, device_open).pressed() {
        state.ui.toggle_device_editor();
    }
    let clip_open = matches!(
        state.ui.currently_opened,
        Some(OpenedEditor::ClipEditor | OpenedEditor::MidiEditor)
    );
    if icon_button(&mut row, "status.clip", Icon::Clip, clip_open).pressed() {
        state.ui.toggle_clip_editor(state.doc);
    }
    row.spacer(vec2(12.0, 0.0));
    let (action, id) = if device_open {
        ("Hide Device Editor", "status.hide_device")
    } else {
        ("Show Device Editor", "status.show_device")
    };
    if action_button(&mut row, id, action).pressed() {
        state.ui.toggle_device_editor();
    }

    bar.add(row);
    ui.add(bar);
}

#[allow(dead_code)]
fn _keep_notwig_ui_type(_: &NotwigUi) {}

fn color32(color: egui::Color32) -> UiColor {
    UiColor::rgba(color.r(), color.g(), color.b(), color.a())
}

fn project_display_name(doc: &notwig_core::ProjectDoc, runtime: &crate::RuntimeView) -> String {
    runtime
        .bundle_path
        .as_ref()
        .and_then(|path| path.file_stem())
        .and_then(|stem| stem.to_str())
        .filter(|stem| !stem.is_empty())
        .map_or_else(|| doc.meta.name.clone(), str::to_owned)
}

fn app_bar(ui: &mut UiBuilder, state: &mut CoreUiState<'_>, width: f32) {
    let size = vec2(width, APP_BAR_HEIGHT);
    let mut bar = ui.stack(Padding::ZERO);
    bar.rect_filled(
        Rect::from_min_size(Pos2::ZERO, size),
        color32(crate::theme::APP_BAR),
        0.0,
    );
    let mut row = bar.row(6.0, Padding::symmetric(10.0, 4.0));
    let name = project_display_name(state.doc, state.runtime);
    let dirty = if state.runtime.dirty { "*" } else { "" };
    row.label_with_style(
        format!("{name}{dirty}"),
        UiTextStyle {
            font: UiFont::proportional(11.0),
            color: color32(crate::theme::TEXT_PRIMARY),
        },
    );
    if row.button_with_id("app.close", "x").pressed() {
        super::top_bar::request_close_project(state.ctx);
    }
    let gap = (width * 0.5 - 90.0).max(0.0);
    row.spacer(vec2(gap, 0.0));
    row.label_with_style(
        "NOTWIG",
        UiTextStyle {
            font: UiFont::proportional(13.0),
            color: color32(crate::theme::TEXT_PRIMARY),
        },
    );
    bar.add(row);
    ui.add(bar);
}
