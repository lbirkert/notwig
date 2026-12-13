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
    project: &ProjectRuntimeView,
    anchor: Rect,
) {
    const WIDTH: f32 = 210.0;
    const ROW: f32 = 20.0;
    const PAD: f32 = 4.0;
    let recent_rows = project.recent_projects.len().max(1) as f32;
    let recent_height = recent_rows * ROW + PAD * 2.0;
    let separator_height = 7.0;
    let row_count = if cfg!(target_arch = "wasm32") {
        8.0
    } else {
        7.0
    };
    let menu_height = PAD * 2.0 + row_count * ROW + separator_height;
    let rect = Rect::from_min_size(
        egui::pos2(anchor.left(), anchor.bottom()),
        vec2(WIDTH, menu_height),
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
    let mut y = PAD;
    let mut recent_open = state.top_file_recent_open;
    let recent = file_menu_row(
        &mut list,
        "top.file.recent",
        Icon::History,
        "Recent Projects",
        WIDTH,
        y,
        true,
    );
    if recent.hovered() {
        recent_open = true;
    }
    if recent.pressed() {
        recent_open = !recent_open;
    }
    if recent_open {
        let sub_rect = Rect::from_min_size(Pos2::new(WIDTH, y), vec2(200.0, recent_height));
        let mut sub = list.child_at(sub_rect);
        sub.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, sub_rect.size()),
            color32(crate::shell::theme::PANEL),
            4.0,
        );
        sub.paint_rect_stroke(
            Rect::from_min_size(Pos2::ZERO, sub_rect.size()),
            color32(crate::shell::theme::GRID),
            1.0,
            4.0,
        );
        let mut sub_y = PAD;
        if project.recent_projects.is_empty() {
            file_menu_row(
                &mut sub,
                "top.file.recent.empty",
                Icon::History,
                "No recent projects",
                200.0,
                sub_y,
                false,
            );
        } else {
            for recent in &project.recent_projects {
                let row = file_menu_row(
                    &mut sub,
                    format!("top.file.recent.{}", recent.key),
                    Icon::History,
                    &recent.label,
                    200.0,
                    sub_y,
                    false,
                );
                if row.pressed() {
                    state.emit(UiIntent::OpenProjectNamed(recent.key.clone()));
                    state.top_file_open = false;
                    recent_open = false;
                }
                sub_y += ROW;
            }
        }
        sub.set_min_size(sub_rect.size());
        list.overlay(sub, sub_rect);
    }
    y += ROW;
    for (id, icon, label, intent) in [
        (
            "top.file.new",
            Icon::FilePlus,
            "New Project",
            UiIntent::NewProject,
        ),
        (
            "top.file.open",
            Icon::FolderOpen,
            "Open Project",
            UiIntent::OpenProject,
        ),
        ("top.file.save", Icon::Save, "Save Project", UiIntent::Save),
        (
            "top.file.save_as",
            Icon::SaveAll,
            "Save As",
            UiIntent::SaveAs,
        ),
    ] {
        if file_menu_row(&mut list, id, icon, label, WIDTH, y, false).pressed() {
            state.emit(intent);
            state.top_file_open = false;
        }
        y += ROW;
    }
    if cfg!(target_arch = "wasm32") {
        if file_menu_row(
            &mut list,
            "top.file.download",
            Icon::Download,
            "Download Project",
            WIDTH,
            y,
            false,
        )
        .pressed()
        {
            state.emit(UiIntent::DownloadProject);
            state.top_file_open = false;
        }
        y += ROW;
    }
    list.paint_rect_filled(
        Rect::from_min_size(Pos2::new(6.0, y + 3.0), vec2(WIDTH - 12.0, 1.0)),
        color32(crate::shell::theme::GRID),
        0.0,
    );
    y += separator_height;
    if file_menu_row(
        &mut list,
        "top.file.import",
        Icon::FileAudio,
        "Import Audio…",
        WIDTH,
        y,
        false,
    )
    .pressed()
    {
        state.emit(UiIntent::ImportAudio);
        state.top_file_open = false;
    }
    y += ROW;
    if file_menu_row(
        &mut list,
        "top.file.settings",
        Icon::Settings,
        "Settings…",
        WIDTH,
        y,
        false,
    )
    .pressed()
    {
        state.open_settings();
        state.top_file_open = false;
    }
    y += ROW;
    if file_menu_row(
        &mut list,
        "top.file.render",
        Icon::FileDown,
        "Render Mixdown…",
        WIDTH,
        y,
        false,
    )
    .pressed()
    {
        render.open(doc);
        state.render_open = true;
        state.top_file_open = false;
    }
    state.top_file_recent_open = recent_open;
    list.set_min_size(rect.size());
    ui.overlay(list, rect);
}

#[allow(clippy::too_many_arguments)]
fn file_menu_row(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    icon: Icon,
    label: &str,
    width: f32,
    top: f32,
    has_submenu: bool,
) -> notwig_ui::Response {
    let theme = Theme::default();
    let size = vec2(width, 20.0);
    let mut row = ui.stack(Padding::ZERO);
    row.set_min_size(size);
    let response = ui.add_with_response(row, id);
    if response.hovered() {
        ui.paint_rect_at(
            Pos2::ZERO,
            response.rect,
            Some(theme.grid_strong),
            None,
            3.0,
        );
    }
    let icon_color = if response.hovered() {
        theme.text
    } else {
        theme.text_muted
    };
    let mut icon_label = ui.stack(Padding::ZERO);
    icon_label.label_centered(
        icon.glyph().to_string(),
        UiTextStyle {
            font: UiFont {
                size: 13.0,
                family: UiFontFamily::Name("Lucide".into()),
            },
            color: icon_color,
        },
        Vec2::splat(18.0),
    );
    ui.overlay(
        icon_label,
        Rect::from_min_size(Pos2::new(5.0, top + 1.0), Vec2::splat(18.0)),
    );
    let mut text = ui.stack(Padding::ZERO);
    text.label_left_centered(
        label,
        UiTextStyle {
            font: UiFont::proportional(12.0),
            color: theme.text,
        },
        vec2(width - 27.0, 20.0),
    );
    ui.overlay(
        text,
        Rect::from_min_size(Pos2::new(27.0, top), vec2(width - 27.0, 20.0)),
    );
    if has_submenu {
        let mut arrow = ui.stack(Padding::ZERO);
        arrow.label_centered(
            "›".to_owned(),
            UiTextStyle {
                font: UiFont::proportional(11.0),
                color: theme.text_muted,
            },
            vec2(12.0, 20.0),
        );
        ui.overlay(
            arrow,
            Rect::from_min_size(Pos2::new(width - 20.0, top), vec2(12.0, 20.0)),
        );
    }
    response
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
