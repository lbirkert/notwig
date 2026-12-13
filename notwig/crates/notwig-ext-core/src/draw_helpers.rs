//! Exact host drawing for the shell chrome panes, invoked through extension points.
use teilbar_ui::ui_scope;

use egui::emath::{Pos2, Rect, Vec2, vec2};
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiColor, UiFont, UiFontFamily, UiTextStyle};
use teilbar_ui::UiBuilder;

use crate::shell::intent::UiIntent;
use crate::state::{AppRenderState, AppShellState, ProjectRuntimeView};
use notwig_core::ProjectDoc;
use notwig_ui::shell_widgets::icons::Icon;

pub(crate) fn icon_style(theme: Theme, selected: bool) -> UiTextStyle {
    UiTextStyle {
        font: UiFont {
            size: 15.0,
            family: UiFontFamily::Name("Lucide".into()),
        },
        color: if selected {
            theme.accent
        } else {
            UiColor::WHITE
        },
    }
}

pub(crate) fn icon_button(
    ui: &mut UiBuilder,
    id: &str,
    icon: Icon,
    selected: bool,
) -> notwig_ui::Response {
    icon_button_sized(ui, id, icon, selected, vec2(30.0, 24.0), false)
}

pub(crate) fn top_icon_button(
    ui: &mut UiBuilder,
    id: &str,
    icon: Icon,
    selected: bool,
) -> notwig_ui::Response {
    icon_button_sized(ui, id, icon, selected, vec2(30.0, 24.0), true)
}

pub(crate) fn icon_button_sized(
    ui: &mut UiBuilder,
    id: &str,
    icon: Icon,
    selected: bool,
    size: Vec2,
    filled: bool,
) -> notwig_ui::Response {
    let theme = Theme::default();
    let mut stack = ui.stack(Padding::ZERO);
    if filled {
        stack.paint_rect_filled(Rect::from_min_size(Pos2::ZERO, size), theme.panel, 2.0);
    }
    stack.paint_rect_stroke(Rect::from_min_size(Pos2::ZERO, size), theme.grid, 1.0, 2.0);
    if selected {
        stack.paint_rect_filled(Rect::from_min_size(Pos2::ZERO, size), theme.accent_dim, 3.0);
    }
    stack.set_min_size(size);
    let response = ui.add_with_response(stack, id);
    let mut label = ui.stack(Padding::ZERO);
    label.label_centered(
        icon.glyph().to_string(),
        icon_style(theme, selected),
        response.rect.size(),
    );
    ui.overlay(label, response.rect);
    if response.hovered() && !selected {
        ui.paint_rect_at(
            Pos2::ZERO,
            response.rect,
            Some(if filled {
                theme.grid_strong
            } else {
                theme.panel_light
            }),
            None,
            3.0,
        );
    }
    response
}

pub(crate) fn vertical_separator(row: &mut UiBuilder, height: f32) {
    let theme = Theme::default();
    ui_scope!(row.stack(Padding::ZERO), {
        row.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, vec2(1.0, height)),
            theme.grid,
            0.0,
        );
        row.set_min_size(vec2(1.0, height));
    });
}

pub(crate) fn action_button(ui: &mut UiBuilder, id: &str, text: &str) -> notwig_ui::Response {
    let theme = Theme::default();
    let style = UiTextStyle {
        font: UiFont::proportional(13.0),
        color: theme.text_muted,
    };
    let mut child = ui.child();
    let mut hidden = style.clone();
    hidden.color = UiColor::rgba(0, 0, 0, 0);
    child.label_with_style(text, hidden);
    let response = ui.add_with_response(child, id);
    let mut label = ui.stack(Padding::ZERO);
    label.label_centered(text, style, response.rect.size());
    ui.overlay(label, response.rect.translate(vec2(9.0, 4.0)));
    response
}

pub(crate) fn color32(color: egui::Color32) -> UiColor {
    UiColor::rgba(color.r(), color.g(), color.b(), color.a())
}

pub(crate) fn position_text(time: notwig_core::TimeMus, tempo_bpm: f64) -> String {
    let seconds = (time.as_f64() * 60.0 / tempo_bpm.max(1.0)).max(0.0);
    let minutes = (seconds / 60.0).floor() as u64;
    let seconds = seconds % 60.0;
    format!("{minutes}:{seconds:06.3}")
}

pub(crate) fn blue() -> UiColor {
    UiColor::rgb(104, 164, 236)
}

pub(crate) fn cpu_widget(ui: &mut UiBuilder, cpu: f32) -> notwig_ui::Response {
    let mut child = ui.stack(Padding::ZERO);
    let size = vec2(56.0, 26.0);
    let blue = UiColor::rgba(80, 145, 230, 255);
    let icon = Rect::from_center_size(Pos2::new(9.0, 13.0), Vec2::splat(10.0));
    child.paint_rect_stroke(icon, blue, 1.0, 1.0);
    for offset in [-3.0_f32, 0.0, 3.0] {
        child.paint_line(
            vec![
                Pos2::new(icon.left() - 2.0, icon.center().y + offset),
                Pos2::new(icon.left(), icon.center().y + offset),
            ],
            blue,
            1.0,
            size,
        );
        child.paint_line(
            vec![
                Pos2::new(icon.right(), icon.center().y + offset),
                Pos2::new(icon.right() + 2.0, icon.center().y + offset),
            ],
            blue,
            1.0,
            size,
        );
    }
    let bar = Rect::from_min_max(Pos2::new(21.0, 10.5), Pos2::new(54.0, 15.5));
    child.paint_rect_filled(bar, color32(crate::shell::theme::GRID), 0.0);
    let fill = Rect::from_min_max(
        bar.min,
        Pos2::new(
            bar.left() + bar.width() * cpu.clamp(0.0, 100.0) / 100.0,
            bar.bottom(),
        ),
    );
    child.paint_rect_filled(fill, blue, 0.0);
    child.set_min_size(size);
    ui.add_with_response(child, "top.cpu")
}

pub(crate) fn file_menu(
    ui: &mut UiBuilder,
    state: &mut AppShellState,
    render: &mut AppRenderState,
    doc: &ProjectDoc,
    anchor: Rect,
) {
    let options = [
        ("top.file.new", "New Project", UiIntent::NewProject),
        ("top.file.open", "Open Project", UiIntent::OpenProject),
        ("top.file.save", "Save Project", UiIntent::Save),
        ("top.file.save_as", "Save As", UiIntent::SaveAs),
        ("top.file.import", "Import Audio", UiIntent::ImportAudio),
        ("top.file.quit", "Quit", UiIntent::Quit),
    ];
    let rect = Rect::from_min_size(
        egui::pos2(anchor.left(), anchor.bottom()),
        vec2(210.0, options.len() as f32 * 24.0 + 8.0),
    );
    let mut list = ui.child_at(rect);
    list.paint_rect_filled(
        Rect::from_min_size(Pos2::ZERO, rect.size()),
        color32(crate::shell::theme::PANEL),
        4.0,
    );
    list.paint_rect_stroke(
        Rect::from_min_size(Pos2::ZERO, rect.size()),
        color32(crate::shell::theme::GRID),
        1.0,
        4.0,
    );
    for (id, label, intent) in options {
        if list.button_with_id(id, label).pressed() {
            state.emit(intent);
            state.top_file_open = false;
        }
    }
    list.set_min_size(rect.size());
    if list
        .button_with_id("top.file.settings", "Settings")
        .pressed()
    {
        state.open_settings();
        state.top_file_open = false;
    }
    if list
        .button_with_id("top.file.render", "Render Mixdown")
        .pressed()
    {
        render.open(doc);
        state.render_open = true;
        state.top_file_open = false;
    }
    ui.overlay(list, rect);
}

pub(crate) fn project_display_name(
    doc: &notwig_core::ProjectDoc,
    project: &ProjectRuntimeView,
) -> String {
    project
        .bundle_path
        .as_ref()
        .and_then(|path| path.file_stem())
        .and_then(|stem| stem.to_str())
        .filter(|stem| !stem.is_empty())
        .map_or_else(|| doc.meta.name.clone(), str::to_owned)
}
