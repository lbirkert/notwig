//! Builder-based shell region.

use std::sync::Arc;

use egui::emath::{Pos2, Rect, Vec2, vec2};
use notwig_ext_core::{ExtensionError, Task};
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiColor, UiFont, UiFontFamily, UiTextStyle};
use teilbar_ui::UiBuilder;

use crate::intent::UiIntent;
use crate::regions::{
    AppBarRegion, ArrangerRegion, AudioEditorBottomPanelRegion, AutomationEditorRegion,
    CommandPaletteRegion, DeviceEditorRegion, MidiEditorBottomPanelRegion, ShellRegion,
    SidebarRegion, StatusBarRegion, TopBarRegion, WindowsRegion,
};
use crate::state::OpenedEditor;
use crate::ui_state::CoreUiState;
use crate::{AppUiState, Icon};

const APP_BAR_HEIGHT: f32 = 28.0;
const TOP_BAR_HEIGHT: f32 = 34.0;
const STATUS_BAR_HEIGHT: f32 = 40.0;
const AUDIO_EDITOR_HEIGHT: f32 = 420.0;
const MIDI_EDITOR_HEIGHT: f32 = 440.0;
const AUTOMATION_EDITOR_HEIGHT: f32 = 300.0;
const DEVICE_EDITOR_HEIGHT: f32 = 260.0;
const EXTENSION_PANEL_HEIGHT: f32 = 300.0;

/// Width of the builder sidebar.
pub const SIDEBAR_WIDTH: f32 = 250.0;
/// Height of the builder chrome above the body.
pub const SHELL_TOP_HEIGHT: f32 = APP_BAR_HEIGHT + TOP_BAR_HEIGHT;
/// Height of the builder chrome below the body.
pub const SHELL_BOTTOM_HEIGHT: f32 = STATUS_BAR_HEIGHT;

/// Shell region that draws the builder chrome and hosts the legacy body leaf.
#[derive(Clone, Default)]
pub struct BuilderShellRegion {
    sidebar: Option<Arc<dyn SidebarRegion>>,
    arranger: Option<Arc<dyn ArrangerRegion>>,
    audio_editor: Option<Arc<dyn AudioEditorBottomPanelRegion>>,
    midi_editor: Option<Arc<dyn MidiEditorBottomPanelRegion>>,
    device_editor: Option<Arc<dyn DeviceEditorRegion>>,
    automation_editor: Option<Arc<dyn AutomationEditorRegion>>,
    app_bar: Option<Arc<dyn AppBarRegion>>,
    top_bar: Option<Arc<dyn TopBarRegion>>,
    status_bar: Option<Arc<dyn StatusBarRegion>>,
    windows: Option<Arc<dyn WindowsRegion>>,
    command_palette: Option<Arc<dyn CommandPaletteRegion>>,
}

impl BuilderShellRegion {
    /// Creates a shell with the composed regions.
    #[must_use]
    pub fn with_regions(
        sidebar: Arc<dyn SidebarRegion>,
        arranger: Arc<dyn ArrangerRegion>,
        audio_editor: Arc<dyn AudioEditorBottomPanelRegion>,
        midi_editor: Arc<dyn MidiEditorBottomPanelRegion>,
        device_editor: Arc<dyn DeviceEditorRegion>,
        automation_editor: Arc<dyn AutomationEditorRegion>,
    ) -> Self {
        Self {
            sidebar: Some(sidebar),
            arranger: Some(arranger),
            audio_editor: Some(audio_editor),
            midi_editor: Some(midi_editor),
            device_editor: Some(device_editor),
            automation_editor: Some(automation_editor),
            app_bar: None,
            top_bar: None,
            status_bar: None,
            windows: None,
            command_palette: None,
        }
    }

    /// Uses explicit pane implementations supplied by the core extension.
    #[must_use]
    pub fn with_panes(
        mut self,
        app_bar: Arc<dyn AppBarRegion>,
        top_bar: Arc<dyn TopBarRegion>,
        status_bar: Arc<dyn StatusBarRegion>,
        windows: Arc<dyn WindowsRegion>,
        command_palette: Arc<dyn CommandPaletteRegion>,
    ) -> Self {
        self.app_bar = Some(app_bar);
        self.top_bar = Some(top_bar);
        self.status_bar = Some(status_bar);
        self.windows = Some(windows);
        self.command_palette = Some(command_palette);
        self
    }

    fn app_bar(&self) -> Arc<dyn AppBarRegion> {
        self.app_bar.clone().unwrap_or_else(|| Arc::new(CoreAppBar))
    }

    fn top_bar(&self) -> Arc<dyn TopBarRegion> {
        self.top_bar.clone().unwrap_or_else(|| Arc::new(CoreTopBar))
    }

    fn status_bar(&self) -> Arc<dyn StatusBarRegion> {
        self.status_bar
            .clone()
            .unwrap_or_else(|| Arc::new(CoreStatusBar))
    }

    fn windows(&self) -> Arc<dyn WindowsRegion> {
        self.windows
            .clone()
            .unwrap_or_else(|| Arc::new(CoreWindows))
    }

    fn command_palette(&self) -> Arc<dyn CommandPaletteRegion> {
        self.command_palette
            .clone()
            .unwrap_or_else(|| Arc::new(CoreCommandPalette))
    }
}

impl ShellRegion for BuilderShellRegion {
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        mut root: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>> {
        let mut ui = root.column(0.0, Padding::ZERO);
        let available = ui.available_size();
        let app_bar = self.app_bar();
        let _ = notwig_ext_core::block_on(app_bar.draw(state, &mut ui));
        let top_bar = self.top_bar();
        let _ = notwig_ext_core::block_on(top_bar.draw(state, &mut ui));
        let body_height =
            (available.y - APP_BAR_HEIGHT - TOP_BAR_HEIGHT - STATUS_BAR_HEIGHT).max(0.0);
        if let Some(sidebar) = self.sidebar.clone()
            && state.ui.show_info
        {
            let mut row = ui.row(0.0, Padding::ZERO);
            let sidebar_width = state.ui.sidebar_width.clamp(160.0, 520.0);
            let sidebar_ui = row.child_sized(vec2(sidebar_width, body_height));
            let sidebar_ui = match notwig_ext_core::block_on(sidebar.draw(state, sidebar_ui)) {
                Ok(sidebar_ui) => sidebar_ui,
                Err(_error) => row.child_at(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(SIDEBAR_WIDTH, body_height),
                )),
            };
            row.add(sidebar_ui);
            let mut divider = row.child_sized(vec2(6.0, body_height));
            let divider_response = notwig_ui::widgets::resize_handle_axis(
                &mut divider,
                "sidebar.resize",
                vec2(6.0, body_height),
                false,
            );
            let divider_theme = Theme::default();
            divider.paint_rect_filled(
                Rect::from_min_size(Pos2::new(2.0, 0.0), vec2(1.0, body_height)),
                divider_theme.grid,
                0.0,
            );
            let divider_rect = divider.min_rect();
            if divider_response.dragged() {
                let width =
                    (state.ui.sidebar_width + divider_response.drag_delta().x).clamp(80.0, 520.0);
                if width < 120.0 {
                    state.ui.show_info = false;
                    state.ui.sidebar_width = 250.0;
                } else {
                    state.ui.sidebar_width = width;
                }
            }
            row.add(divider);
            if let Some(pointer) = row.input().pointer_pos
                && divider_rect.contains(pointer)
            {
                let theme = Theme::default();
                let rect = Rect::from_min_size(pointer + vec2(12.0, 12.0), vec2(150.0, 20.0));
                let mut tip = row.child_at(rect);
                tip.paint_rect(
                    Rect::from_min_size(Pos2::ZERO, rect.size()),
                    Some(theme.panel_light),
                    Some((theme.grid_strong, 1.0)),
                    4.0,
                );
                tip.label_with_style(
                    "Drag left to collapse",
                    UiTextStyle {
                        font: UiFont::proportional(11.0),
                        color: theme.text,
                    },
                );
                row.overlay(tip, rect);
            }
            let main_width = (available.x - sidebar_width - 6.0).max(1.0);
            let mut main = row.column(0.0, Padding::ZERO);
            let device_open =
                state.ui.currently_opened == Some(crate::state::OpenedEditor::DeviceEditor);
            let automation_open = state.ui.currently_opened
                == Some(crate::state::OpenedEditor::AutomationEditor)
                && state.ui.automation_editor.is_some();
            let audio_open = state.ui.clip_editor.is_some() && !device_open;
            let midi_open = state.ui.midi_editor.is_some() && !audio_open && !device_open;
            let extension_panel = state.ui.extension_bottom_panel.clone();
            let stored_extension_height = if state.ui.extension_panel_height > 0.0 {
                state.ui.extension_panel_height
            } else {
                EXTENSION_PANEL_HEIGHT
            };
            let extension_height = if extension_panel.is_some() {
                stored_extension_height.clamp(100.0, (body_height - 240.0).max(100.0))
            } else {
                0.0
            };
            let extension_handle_height = if extension_panel.is_some() { 6.0 } else { 0.0 };
            if extension_panel.is_some() {
                state.ui.extension_panel_height = extension_height;
            }
            let editor_open = device_open || automation_open || audio_open || midi_open;
            let preferred_height = if device_open {
                DEVICE_EDITOR_HEIGHT
            } else if automation_open {
                AUTOMATION_EDITOR_HEIGHT
            } else if midi_open {
                MIDI_EDITOR_HEIGHT
            } else {
                AUDIO_EDITOR_HEIGHT
            };
            let stored_height = if state.ui.editor_panel_height > 0.0 {
                state.ui.editor_panel_height
            } else {
                preferred_height
            };
            let editor_height = if editor_open {
                if body_height < 380.0 {
                    body_height
                } else {
                    stored_height.clamp(
                        120.0,
                        (body_height - extension_height - extension_handle_height - 120.0)
                            .max(120.0),
                    )
                }
            } else {
                0.0
            };
            let handle_height = if editor_height > 0.0 { 6.0 } else { 0.0 };
            let arranger_height = (body_height
                - editor_height
                - handle_height
                - extension_height
                - extension_handle_height)
                .max(0.0);
            if let Some(arranger) = self.arranger.clone()
                && arranger_height > 40.0
            {
                let arranger_ui = main.child_sized(vec2(main_width, arranger_height));
                let arranger_ui = match notwig_ext_core::block_on(arranger.draw(state, arranger_ui))
                {
                    Ok(arranger_ui) => arranger_ui,
                    Err(_error) => main.child_at(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        vec2(main_width, arranger_height),
                    )),
                };
                main.add(arranger_ui);
            }
            if editor_height > 0.0 {
                let mut handle = main.child_sized(vec2(main_width, handle_height));
                let handle_response = notwig_ui::widgets::resize_handle_axis(
                    &mut handle,
                    "editor.panel.resize",
                    vec2(main_width, handle_height),
                    true,
                );
                if handle_response.dragged() {
                    state.ui.editor_panel_height = (state.ui.editor_panel_height
                        - handle_response.drag_delta().y)
                        .clamp(120.0, (body_height - extension_height - 120.0).max(120.0));
                }
                notwig_ui::widgets::tooltip(&mut handle, &handle_response, "Drag down to close");
                main.add(handle);
                let editor_ui = if let Some(automation_editor) = self.automation_editor.clone()
                    && automation_open
                {
                    let editor_ui = main.child_sized(vec2(main_width, editor_height));
                    match notwig_ext_core::block_on(automation_editor.draw(state, editor_ui)) {
                        Ok(editor_ui) => editor_ui,
                        Err(_error) => main.child_at(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            vec2(main_width, editor_height),
                        )),
                    }
                } else if let Some(device_editor) = self.device_editor.clone()
                    && device_open
                {
                    let editor_ui = main.child_sized(vec2(main_width, editor_height));
                    match notwig_ext_core::block_on(device_editor.draw(state, editor_ui)) {
                        Ok(editor_ui) => editor_ui,
                        Err(_error) => main.child_at(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            vec2(main_width, editor_height),
                        )),
                    }
                } else if let Some(audio_editor) = self.audio_editor.clone()
                    && audio_open
                {
                    let editor_ui = main.child_sized(vec2(main_width, editor_height));
                    match notwig_ext_core::block_on(audio_editor.draw(state, editor_ui)) {
                        Ok(editor_ui) => editor_ui,
                        Err(_error) => main.child_at(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            vec2(main_width, editor_height),
                        )),
                    }
                } else if let Some(midi_editor) = self.midi_editor.clone()
                    && midi_open
                {
                    let editor_ui = main.child_sized(vec2(main_width, editor_height));
                    match notwig_ext_core::block_on(midi_editor.draw(state, editor_ui)) {
                        Ok(editor_ui) => editor_ui,
                        Err(_error) => main.child_at(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            vec2(main_width, editor_height),
                        )),
                    }
                } else {
                    main.child_at(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        vec2(main_width, editor_height),
                    ))
                };
                main.add(editor_ui);
            }
            if extension_panel.is_some() {
                let mut handle = main.child_sized(vec2(main_width, extension_handle_height));
                let handle_response = notwig_ui::widgets::resize_handle_axis(
                    &mut handle,
                    "extension.panel.resize",
                    vec2(main_width, extension_handle_height),
                    true,
                );
                if handle_response.dragged() {
                    state.ui.extension_panel_height = (extension_height
                        - handle_response.drag_delta().y)
                        .clamp(100.0, (body_height - 240.0).max(100.0));
                }
                notwig_ui::widgets::tooltip(&mut handle, &handle_response, "Drag down to close");
                main.add(handle);
            }
            if let Some(panel_id) = extension_panel {
                let theme = Theme::default();
                let mut panel = main.child_sized(vec2(main_width, extension_height));
                let mut column = panel.column(4.0, Padding::same(6.0));
                let mut header = column.row(8.0, Padding::ZERO);
                header.label_with_style(
                    "Extension Panel",
                    UiTextStyle {
                        font: UiFont::proportional(13.0),
                        color: theme.text,
                    },
                );
                if header
                    .button_with_id("extension_bottom_panel.close", "Close")
                    .pressed()
                {
                    state.ui.close_extension_bottom_panel();
                }
                column.add(header);
                column.guest_egui(
                    format!(
                        "{}{panel_id}",
                        crate::views::bottom_panel::EXTENSION_BOTTOM_PANEL_LEAF_PREFIX
                    ),
                    vec2(main_width - 12.0, (extension_height - 44.0).max(1.0)),
                );
                panel.add(column);
                main.add(panel);
            }
            row.add(main);
            ui.add(row);
        } else if let Some(arranger) = self.arranger.clone() {
            let arranger_ui = ui.child_sized(vec2(available.x, body_height));
            let arranger_ui = match notwig_ext_core::block_on(arranger.draw(state, arranger_ui)) {
                Ok(arranger_ui) => arranger_ui,
                Err(_error) => ui.child_at(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(available.x, body_height),
                )),
            };
            ui.add(arranger_ui);
        }
        let status_bar = self.status_bar();
        let _ = notwig_ext_core::block_on(status_bar.draw(state, &mut ui));
        let command_palette = self.command_palette();
        let _ = notwig_ext_core::block_on(command_palette.draw(state, &mut ui));
        overlays(&mut ui, state);
        let windows = self.windows();
        let _ = notwig_ext_core::block_on(windows.draw(state, &mut ui));
        root.add(ui);
        Task::ready(Ok(root))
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
        stack.paint_rect_filled(Rect::from_min_size(Pos2::ZERO, size), theme.accent_dim, 3.0);
    }
    stack.label_centered(icon.glyph().to_string(), icon_style(theme, selected), size);
    stack.set_min_size(size);
    let response = ui.add_with_response(stack, id);
    if response.hovered() && !selected {
        ui.paint_rect_at(
            Pos2::ZERO,
            response.rect,
            Some(theme.panel_light),
            None,
            3.0,
        );
    }
    response
}

fn vertical_separator(row: &mut UiBuilder, height: f32) {
    let theme = Theme::default();
    let mut separator = row.stack(Padding::ZERO);
    separator.paint_rect_filled(
        Rect::from_min_size(Pos2::ZERO, vec2(1.0, height)),
        theme.grid,
        0.0,
    );
    separator.set_min_size(vec2(1.0, height));
    row.add(separator);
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

#[allow(dead_code)]
fn _keep_notwig_ui_type(_: &AppUiState) {}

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

fn position_text(time: notwig_core::TimeMus, tempo_bpm: f64) -> String {
    let seconds = (time.as_f64() * 60.0 / tempo_bpm.max(1.0)).max(0.0);
    let minutes = (seconds / 60.0).floor() as u64;
    let seconds = seconds % 60.0;
    format!("{minutes}:{seconds:06.3}")
}

fn blue() -> UiColor {
    UiColor::rgb(104, 164, 236)
}

fn cpu_widget(ui: &mut UiBuilder, cpu: f32) -> notwig_ui::Response {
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
    child.paint_rect_filled(bar, color32(crate::theme::GRID), 0.0);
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

fn file_menu(ui: &mut UiBuilder, state: &mut CoreUiState<'_>, anchor: Rect) {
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
        color32(crate::theme::PANEL),
        4.0,
    );
    list.paint_rect_stroke(
        Rect::from_min_size(Pos2::ZERO, rect.size()),
        color32(crate::theme::GRID),
        1.0,
        4.0,
    );
    for (id, label, intent) in options {
        if list.button_with_id(id, label).pressed() {
            state.ui.emit(intent);
            state.ui.top_file_open = false;
        }
    }
    list.set_min_size(rect.size());
    if list
        .button_with_id("top.file.settings", "Settings")
        .pressed()
    {
        state.ui.open_settings(state.runtime);
        state.ui.top_file_open = false;
    }
    if list
        .button_with_id("top.file.render", "Render Mixdown")
        .pressed()
    {
        state.ui.open_render(state.doc);
        state.ui.top_file_open = false;
    }
    ui.overlay(list, rect);
}

fn panel_child(ui: &mut UiBuilder, rect: Rect, fill: UiColor, stroke: UiColor) -> UiBuilder {
    let mut panel = ui.child_at(rect);
    let background = Rect::from_min_size(Pos2::ZERO, rect.size());
    panel.paint_rect_filled(background, fill, 4.0);
    panel.paint_rect_stroke(background, stroke, 1.0, 4.0);
    panel
}

#[derive(Clone, Copy)]
enum OverlayAnchor {
    RightTop,
    CenterTop,
}

fn anchored_rect(screen: Rect, size: Vec2, anchor: OverlayAnchor, offset_y: f32) -> Rect {
    let x = match anchor {
        OverlayAnchor::RightTop => screen.right() - size.x - 12.0,
        OverlayAnchor::CenterTop => screen.center().x - size.x * 0.5,
    };
    Rect::from_min_size(Pos2::new(x, screen.top() + offset_y), size)
}

fn overlays(ui: &mut UiBuilder, state: &mut CoreUiState<'_>) {
    let theme = notwig_ui::Theme::default();
    let screen = state.ctx.screen_rect();
    state
        .ui
        .state
        .expire_notifications(state.ctx.input(|input| input.time));

    let mut offset = if state.ui.render_progress.is_some() {
        118.0
    } else {
        12.0
    };
    let notes = state.ui.state.notifications.clone();
    for (index, note) in notes.iter().enumerate() {
        let color = match note.kind {
            crate::state::NotificationKind::Info => theme.text_muted,
            crate::state::NotificationKind::Warning => theme.accent,
            crate::state::NotificationKind::Error => UiColor::rgb(240, 120, 110),
        };
        let has_bar = note.progress.is_some() || note.indeterminate;
        let height = if has_bar { 56.0 } else { 40.0 };
        let rect = anchored_rect(screen, vec2(300.0, height), OverlayAnchor::RightTop, offset);
        offset += height + 6.0;
        let mut panel = panel_child(ui, rect, theme.panel_light, color);
        let mut column = panel.column(4.0, Padding::symmetric(10.0, 8.0));
        let mut row = column.row(8.0, Padding::ZERO);
        row.label_with_style(
            note.message.clone(),
            UiTextStyle {
                font: UiFont::proportional(12.0),
                color,
            },
        );
        if row
            .button_with_id(format!("notification.{index}.dismiss"), "x")
            .pressed()
        {
            state.ui.state.remove_notification(index);
        }
        column.add(row);
        if has_bar {
            let bar_size = vec2(278.0, 4.0);
            let mut bar = column.stack(Padding::ZERO);
            bar.paint_rect_filled(Rect::from_min_size(Pos2::ZERO, bar_size), theme.grid, 2.0);
            if note.indeterminate {
                let time = state.ctx.input(|input| input.time) as f32;
                let travel = bar_size.x - 56.0;
                let x = (time * 0.12).fract() * travel;
                bar.paint_rect_filled(
                    Rect::from_min_size(Pos2::new(x, 0.0), vec2(56.0, 4.0)),
                    theme.accent,
                    2.0,
                );
            } else if let Some(progress) = note.progress {
                bar.paint_rect_filled(
                    Rect::from_min_size(
                        Pos2::ZERO,
                        vec2(bar_size.x * progress.clamp(0.0, 1.0), 4.0),
                    ),
                    theme.accent,
                    2.0,
                );
            }
            column.add(bar);
            state.ctx.request_repaint();
        }
        panel.add(column);
        ui.overlay(panel, rect);
    }

    if let Some(progress) = state.ui.render_progress {
        let rect = anchored_rect(screen, vec2(260.0, 84.0), OverlayAnchor::RightTop, 12.0);
        let mut panel = panel_child(ui, rect, theme.panel_light, theme.grid_strong);
        let mut column = panel.column(6.0, Padding::same(10.0));
        column.label_with_style(
            format!(
                "Rendering mixdown · {:.0}%",
                progress.clamp(0.0, 1.0) * 100.0
            ),
            UiTextStyle {
                font: UiFont::proportional(13.0),
                color: theme.text,
            },
        );
        let mut bar = column.stack(Padding::ZERO);
        let bar_size = vec2(240.0, 8.0);
        bar.paint_rect_filled(Rect::from_min_size(Pos2::ZERO, bar_size), theme.grid, 4.0);
        bar.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, vec2(240.0 * progress.clamp(0.0, 1.0), 8.0)),
            theme.accent,
            4.0,
        );
        bar.set_min_size(bar_size);
        column.add(bar);
        if column
            .button_with_id("overlay.cancel-render", "Cancel")
            .pressed()
        {
            state.ui.emit(UiIntent::CancelRender);
        }
        panel.add(column);
        ui.overlay(panel, rect);
    }

    if state.runtime.engine_crashed {
        let rect = anchored_rect(screen, vec2(600.0, 44.0), OverlayAnchor::CenterTop, 54.0);
        let mut panel = panel_child(
            ui,
            rect,
            UiColor::rgb(58, 26, 28),
            UiColor::rgb(240, 120, 110),
        );
        let mut row = panel.row(10.0, Padding::symmetric(14.0, 10.0));
        row.label_with_style(
            "The audio engine crashed. Playback is stopped to protect the app.",
            UiTextStyle {
                font: UiFont::proportional(12.0),
                color: UiColor::rgb(255, 200, 195),
            },
        );
        if row
            .button_with_id("overlay.restart-engine", "Restart engine")
            .pressed()
        {
            state.ui.emit(UiIntent::RestartAudioEngine);
        }
        panel.add(row);
        ui.overlay(panel, rect);
    }

    if state.runtime.audio_device_lost {
        let rect = anchored_rect(screen, vec2(640.0, 92.0), OverlayAnchor::CenterTop, 54.0);
        let mut panel = panel_child(
            ui,
            rect,
            UiColor::rgb(58, 48, 24),
            UiColor::rgb(238, 196, 96),
        );
        let mut column = panel.column(4.0, Padding::symmetric(14.0, 10.0));
        column.label_with_style(
            state
                .runtime
                .audio_device_lost_message
                .as_deref()
                .unwrap_or("The audio output device is unavailable."),
            UiTextStyle {
                font: UiFont::proportional(12.0),
                color: UiColor::rgb(255, 232, 178),
            },
        );
        column.label_with_style(
            "Playback is paused. Reconnect the device or choose another output in Audio Settings.",
            UiTextStyle {
                font: UiFont::proportional(11.0),
                color: UiColor::rgb(238, 196, 96),
            },
        );
        let mut row = column.row(8.0, Padding::ZERO);
        if row
            .button_with_id("overlay.retry-audio", "Retry now")
            .pressed()
        {
            state.ui.emit(UiIntent::RestartAudioEngine);
        }
        if row
            .button_with_id("overlay.audio-settings", "Audio settings")
            .pressed()
        {
            state.ui.open_settings(state.runtime);
        }
        column.add(row);
        panel.add(column);
        ui.overlay(panel, rect);
    }
}

fn draw_window(
    ui: &mut UiBuilder,
    state: &mut CoreUiState<'_>,
    key: &str,
    title: &str,
    default_rect: egui::Rect,
    open: bool,
    build: impl FnOnce(&mut UiBuilder, &mut CoreUiState<'_>),
) {
    if !open {
        return;
    }
    let mut rect = *state.ui.window_rects.get(key).unwrap_or(&default_rect);
    notwig_ui::widgets::window(ui, format!("window.{key}"), &mut rect, title, |ui| {
        build(ui, state);
    });
    state.ui.window_rects.insert(key.to_owned(), rect);
}

fn draw_window_closable(
    ui: &mut UiBuilder,
    state: &mut CoreUiState<'_>,
    key: &str,
    title: &str,
    default_rect: egui::Rect,
    open: bool,
    build: impl FnOnce(&mut UiBuilder, &mut CoreUiState<'_>),
) -> bool {
    if !open {
        return false;
    }
    let mut rect = *state.ui.window_rects.get(key).unwrap_or(&default_rect);
    let closed = notwig_ui::widgets::window_with_close(
        ui,
        format!("window.{key}"),
        &mut rect,
        title,
        |ui| {
            build(ui, state);
        },
    );
    state.ui.window_rects.insert(key.to_owned(), rect);
    closed
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BrowserCategory {
    Stock,
    Extension,
    Plugin,
}

#[derive(Clone)]
struct BrowserChoice {
    name: String,
    type_id: String,
    version: notwig_core::SchemaVersion,
    kind: notwig_core::DeviceKind,
    category: BrowserCategory,
}

fn browser_row(
    ui: &mut UiBuilder,
    id: String,
    label: &str,
    selected: bool,
    theme: Theme,
) -> teilbar_ui::Response {
    let mut row = ui.stack(Padding::ZERO);
    let size = vec2(250.0, 22.0);
    row.paint_rect_filled(
        Rect::from_min_size(Pos2::ZERO, size),
        if selected {
            theme.accent_dim
        } else {
            theme.panel
        },
        3.0,
    );
    row.label_left_centered(
        label,
        UiTextStyle {
            font: UiFont::proportional(12.0),
            color: if selected {
                theme.text
            } else {
                theme.text_muted
            },
        },
        vec2(244.0, size.y),
    );
    row.set_min_size(size);
    let response = ui.add_with_response(row, id);
    if response.hovered() {
        ui.set_cursor_icon(crate::UiCursor::PointingHand);
        ui.paint_rect_at(
            response.rect.min,
            Rect::from_min_size(Pos2::ZERO, response.rect.size()),
            None,
            Some((theme.grid_strong, 1.0)),
            3.0,
        );
    }
    response
}

fn device_browser_window(ui: &mut UiBuilder, state: &mut CoreUiState<'_>) {
    let Some(mut browser) = state.ui.device_browser.take() else {
        return;
    };
    let stock = [
        (
            "Tool",
            notwig_core::dsp::stock::TOOL_TYPE_ID,
            notwig_core::DeviceKind::AudioFx,
        ),
        (
            "EQ",
            notwig_core::dsp::stock::EQ_TYPE_ID,
            notwig_core::DeviceKind::AudioFx,
        ),
        (
            "Chain",
            notwig_core::dsp::stock::CHAIN_TYPE_ID,
            notwig_core::DeviceKind::Container,
        ),
    ]
    .into_iter()
    .map(|(name, type_id, kind)| BrowserChoice {
        name: name.to_owned(),
        type_id: type_id.to_owned(),
        version: notwig_core::SchemaVersion::V0,
        kind,
        category: BrowserCategory::Stock,
    })
    .collect::<Vec<_>>();
    let extensions = state
        .ui
        .registry
        .iter()
        .filter(|spec| {
            spec.type_id != notwig_core::dsp::stock::TOOL_TYPE_ID
                && spec.type_id != notwig_core::dsp::stock::EQ_TYPE_ID
                && spec.type_id != notwig_core::dsp::stock::CHAIN_TYPE_ID
        })
        .map(|spec| BrowserChoice {
            name: spec.name.clone(),
            type_id: spec.type_id.clone(),
            version: spec.version,
            kind: spec.kind,
            category: BrowserCategory::Extension,
        })
        .collect::<Vec<_>>();
    let plugins = state
        .runtime
        .plugins
        .iter()
        .map(|plugin| BrowserChoice {
            name: plugin.name.clone(),
            type_id: plugin.type_id.clone(),
            version: notwig_core::SchemaVersion::V0,
            kind: plugin.kind,
            category: BrowserCategory::Plugin,
        })
        .collect::<Vec<_>>();
    let theme = Theme::default();
    let screen = state.ctx.screen_rect();
    let mut rect =
        *state
            .ui
            .window_rects
            .get("device-browser")
            .unwrap_or(&egui::Rect::from_min_size(
                egui::pos2(screen.center().x - 190.0, screen.top() + 100.0),
                vec2(380.0, 440.0),
            ));
    let mut chosen: Option<BrowserChoice> = None;
    let mut close = false;
    notwig_ui::widgets::window(ui, "window.device-browser", &mut rect, "Add Device", |ui| {
        let response = notwig_ui::widgets::text_edit_hint(
            ui,
            "device.browser.search",
            &mut browser.search,
            "Search devices",
        );
        if browser.focus_search {
            ui.request_focus("device.browser.search");
            browser.focus_search = false;
        }
        if response.pressed() {
            browser.selected = 0;
            browser.scroll = 0.0;
        }
        ui.separator();
        let needle = browser.search.to_lowercase();
        let matches = |choice: &BrowserChoice| {
            needle.is_empty()
                || choice.name.to_lowercase().contains(&needle)
                || choice.type_id.to_lowercase().contains(&needle)
        };
        let sections = [
            (
                "STOCK",
                stock
                    .iter()
                    .filter(|choice| matches(choice))
                    .collect::<Vec<_>>(),
            ),
            (
                "EXTENSIONS",
                extensions
                    .iter()
                    .filter(|choice| matches(choice))
                    .collect::<Vec<_>>(),
            ),
            (
                "PLUGINS",
                plugins
                    .iter()
                    .filter(|choice| matches(choice))
                    .collect::<Vec<_>>(),
            ),
        ];
        let all = sections
            .iter()
            .flat_map(|(_, entries)| entries.iter().copied())
            .collect::<Vec<_>>();
        if all.is_empty() {
            browser.selected = 0;
        } else {
            browser.selected = browser.selected.min(all.len() - 1);
        }
        if let Some(choice) = state.ctx.input(|input| {
            if input.key_pressed(egui::Key::ArrowDown) && !all.is_empty() {
                browser.selected = (browser.selected + 1).min(all.len() - 1);
                browser.scroll = (browser.selected as f32 * 22.0 - 88.0).max(0.0);
            }
            if input.key_pressed(egui::Key::ArrowUp) && !all.is_empty() {
                browser.selected = browser.selected.saturating_sub(1);
                browser.scroll = (browser.selected as f32 * 22.0 - 88.0).max(0.0);
            }
            if input.key_pressed(egui::Key::Enter) {
                all.get(browser.selected).map(|choice| (*choice).clone())
            } else {
                None
            }
        }) {
            chosen = Some(choice);
        }
        if state
            .ctx
            .input(|input| input.key_pressed(egui::Key::Escape))
        {
            close = true;
        }
        let mut scroll = vec2(0.0, browser.scroll);
        notwig_ui::widgets::scroll_area(ui, "device.browser.scroll", &mut scroll, 280.0, |area| {
            let mut rows = area.column(2.0, Padding::ZERO);
            let mut index = 0usize;
            for (label, entries) in &sections {
                if entries.is_empty() {
                    continue;
                }
                rows.label_with_style(
                    *label,
                    UiTextStyle {
                        font: UiFont::proportional(10.0),
                        color: theme.text_muted,
                    },
                );
                for choice in entries {
                    let selected = index == browser.selected;
                    index += 1;
                    let tag = match choice.category {
                        BrowserCategory::Stock => "",
                        BrowserCategory::Extension => "EXT",
                        BrowserCategory::Plugin => "PLUGIN",
                    };
                    let prefix = if selected { "> " } else { "  " };
                    let label = if tag.is_empty() {
                        format!("{prefix}{}", choice.name)
                    } else {
                        format!("{prefix}{}  ·  {tag}", choice.name)
                    };
                    if browser_row(
                        &mut rows,
                        format!("device.browser.{}", choice.type_id),
                        &label,
                        selected,
                        theme,
                    )
                    .pressed()
                    {
                        chosen = Some((*choice).clone());
                    }
                }
            }
            rows.label_with_style(
                if all.is_empty() {
                    "No devices match the search."
                } else {
                    ""
                },
                UiTextStyle {
                    font: UiFont::proportional(10.0),
                    color: theme.text_muted,
                },
            );
            area.add(rows);
        });
        browser.scroll = scroll.y;
        if ui
            .button_with_id("device.browser.cancel", "Close")
            .pressed()
        {
            close = true;
        }
    });
    state.ui.window_rects.insert("device-browser".into(), rect);
    if let Some(choice) = chosen {
        match choice.category {
            BrowserCategory::Stock => state.ui.emit(UiIntent::InsertStockDevice {
                track_id: browser.track_id,
                chain_id: browser.chain_id,
                type_id: choice.type_id,
                kind: choice.kind,
                index: Some(browser.index),
            }),
            BrowserCategory::Extension => state.ui.emit(UiIntent::InsertDevice {
                track_id: browser.track_id,
                chain_id: browser.chain_id,
                type_id: choice.type_id,
                version: choice.version,
                kind: choice.kind,
                index: Some(browser.index),
            }),
            BrowserCategory::Plugin => state.ui.emit(UiIntent::InsertPlugin {
                track_id: browser.track_id,
                chain_id: browser.chain_id,
                type_id: choice.type_id,
                kind: choice.kind,
                index: Some(browser.index),
            }),
        }
        state.ui.device_browser = None;
    } else if close {
        state.ui.device_browser = None;
    } else {
        state.ui.device_browser = Some(browser);
    }
}

fn settings_nav_item(
    ui: &mut UiBuilder,
    id: String,
    label: &str,
    selected: bool,
    theme: Theme,
) -> teilbar_ui::Response {
    let mut item = ui.stack(Padding::ZERO);
    let size = vec2(220.0, 24.0);
    item.paint_rect_filled(
        Rect::from_min_size(Pos2::ZERO, size),
        if selected {
            theme.accent_dim
        } else {
            theme.panel
        },
        4.0,
    );
    item.label_left_centered(
        label,
        UiTextStyle {
            font: UiFont::proportional(12.0),
            color: if selected {
                theme.text
            } else {
                theme.text_muted
            },
        },
        vec2(208.0, size.y),
    );
    item.set_min_size(size);
    let response = ui.add_with_response(item, id);
    if response.hovered() {
        ui.set_cursor_icon(crate::UiCursor::PointingHand);
        ui.paint_rect_at(
            response.rect.min,
            Rect::from_min_size(Pos2::ZERO, response.rect.size()),
            None,
            Some((theme.grid_strong, 1.0)),
            4.0,
        );
    }
    response
}

fn settings_category_label(category: crate::views::settings::SettingsCategory) -> &'static str {
    match category {
        crate::views::settings::SettingsCategory::Shortcuts => "Shortcuts",
        crate::views::settings::SettingsCategory::Extensions => "Extensions",
        crate::views::settings::SettingsCategory::Audio => "Audio",
    }
}

fn recovery_window(ui: &mut UiBuilder, state: &mut CoreUiState<'_>) {
    let Some(recovery) = state.runtime.recovery.clone() else {
        return;
    };
    let theme = Theme::default();
    let screen = state.ctx.screen_rect();
    let dim_rect = egui::Rect::from_min_size(egui::Pos2::ZERO, screen.size());
    let mut dim = ui.child_at(screen);
    dim.paint_rect_filled(dim_rect, UiColor::rgba(0, 0, 0, 120), 0.0);
    ui.overlay(dim, screen);
    draw_window(
        ui,
        state,
        "recovery",
        "Recover unsaved changes?",
        egui::Rect::from_min_size(
            egui::pos2(screen.center().x - 260.0, screen.top() + 100.0),
            vec2(520.0, 360.0),
        ),
        true,
        |ui, state| {
            ui.label_with_style(
                "A previous session did not close cleanly. Autosave snapshots are available.",
                UiTextStyle {
                    font: UiFont::proportional(12.0),
                    color: theme.text,
                },
            );
            if recovery.candidates.is_empty() {
                ui.label_with_style(
                    format!("Project: {}", recovery.project_name),
                    UiTextStyle {
                        font: UiFont::proportional(12.0),
                        color: theme.text_muted,
                    },
                );
                if let Some(bundle) = &recovery.bundle {
                    ui.label_with_style(
                        format!("Bundle: {}", bundle.display()),
                        UiTextStyle {
                            font: UiFont::proportional(11.0),
                            color: theme.text_muted,
                        },
                    );
                }
            } else {
                ui.label_with_style(
                    "Select a project to recover or discard its autosaves.",
                    UiTextStyle {
                        font: UiFont::proportional(12.0),
                        color: theme.text_muted,
                    },
                );
                let mut list = ui.column(2.0, Padding::ZERO);
                for candidate in &recovery.candidates {
                    let selected = recovery.selected.as_ref() == Some(&candidate.bundle);
                    let label = format!(
                        "{} {} ({} autosave(s))",
                        if selected { ">" } else { " " },
                        candidate.project_name,
                        candidate.autosave_count
                    );
                    if list
                        .button_with_id(
                            format!("recovery.candidate.{}", candidate.bundle.display()),
                            label,
                        )
                        .pressed()
                    {
                        state
                            .ui
                            .emit(UiIntent::SelectRecoveryCandidate(candidate.bundle.clone()));
                    }
                    list.label_with_style(
                        candidate.bundle.display().to_string(),
                        UiTextStyle {
                            font: UiFont::proportional(10.0),
                            color: theme.text_muted,
                        },
                    );
                }
                ui.add(list);
            }
            if let Some(error) = &recovery.error {
                ui.label_with_style(
                    error.clone(),
                    UiTextStyle {
                        font: UiFont::proportional(11.0),
                        color: UiColor::rgb(240, 120, 110),
                    },
                );
            }
            ui.separator();
            let mut actions = ui.row(8.0, Padding::ZERO);
            if actions
                .button_with_id("recovery.recover", "Recover latest autosave")
                .pressed()
            {
                state.ui.emit(UiIntent::RecoverAutosave);
            }
            if actions
                .button_with_id("recovery.discard", "Discard")
                .pressed()
            {
                state.ui.emit(UiIntent::DiscardRecovery);
            }
            ui.add(actions);
        },
    );
}

/// Built-in app bar implementation.
pub struct CoreAppBar;

impl AppBarRegion for CoreAppBar {
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        ui: &mut UiBuilder,
    ) -> Task<Result<(), ExtensionError>> {
        let width = ui.available_size().x;

        let size = vec2(width, APP_BAR_HEIGHT);
        let mut bar = ui.stack(Padding::ZERO);
        bar.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, size),
            color32(crate::theme::APP_BAR),
            0.0,
        );
        let mut row = bar.row(6.0, Padding::symmetric(10.0, 2.0));
        let name = project_display_name(state.doc, state.runtime);
        let dirty = if state.runtime.dirty { "*" } else { "" };
        let mut project = row.stack(Padding::symmetric(6.0, 2.0));
        let card_width = 80.0;
        let card_size = vec2(card_width, 18.0);
        project.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, card_size),
            color32(crate::theme::PANEL_LIGHT),
            3.0,
        );
        project.paint_rect_stroke(
            Rect::from_min_size(Pos2::ZERO, card_size),
            color32(crate::theme::GRID),
            1.0,
            3.0,
        );
        project.label_with_style(
            format!("{name}{dirty}"),
            UiTextStyle {
                font: UiFont::proportional(11.0),
                color: color32(crate::theme::TEXT_PRIMARY),
            },
        );
        project.set_min_size(card_size);
        let project_response = row.add_with_response(project, "app.project");
        if project_response.hovered() {
            let path = state
                .runtime
                .bundle_path
                .as_ref()
                .map_or_else(|| name.clone(), |path| path.display().to_string());
            notwig_ui::widgets::tooltip(&mut row, &project_response, &path);
        }
        let close = icon_button(&mut row, "app.close", Icon::Close, false);
        if close.hovered() {
            notwig_ui::widgets::tooltip(&mut row, &close, "Close project");
        }
        if close.pressed() {
            state.ui.emit(UiIntent::CloseProject);
        }
        let gap = (width * 0.5 - if width < 800.0 { 188.0 } else { 174.0 }).max(0.0);
        row.spacer(vec2(gap, 0.0));
        let mut brand = row.stack(Padding::ZERO);
        let mark = vec2(14.0, 14.0);
        brand.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, mark),
            color32(crate::theme::TEXT_PRIMARY),
            3.0,
        );
        brand.label_centered(
            "N",
            UiTextStyle {
                font: UiFont::proportional(10.0),
                color: color32(crate::theme::APP_BAR),
            },
            mark,
        );
        brand.set_min_size(mark);
        row.add(brand);
        row.label_with_style(
            "NOTWIG",
            UiTextStyle {
                font: UiFont::proportional(13.0),
                color: color32(crate::theme::TEXT_PRIMARY),
            },
        );
        bar.paint_rect_filled(
            Rect::from_min_size(Pos2::new(0.0, size.y - 1.0), vec2(width, 1.0)),
            color32(crate::theme::GRID_STRONG),
            0.0,
        );
        bar.add(row);
        bar.set_min_size(size);
        ui.add(bar);
        Task::ready(Ok(()))
    }
}

/// Built-in top bar implementation.
pub struct CoreTopBar;

impl TopBarRegion for CoreTopBar {
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        ui: &mut UiBuilder,
    ) -> Task<Result<(), ExtensionError>> {
        let width = ui.available_size().x;

        let size = vec2(width, TOP_BAR_HEIGHT);
        let mut bar = ui.stack(Padding::ZERO);
        bar.set_clip_rect(Rect::from_min_size(Pos2::ZERO, size));
        bar.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, size),
            color32(crate::theme::PANEL_LIGHT),
            0.0,
        );
        let mut row = bar.row(4.0, Padding::symmetric(8.0, 2.0));
        row.set_clip_rect(Rect::from_min_size(Pos2::ZERO, size));

        let mut file = row.stack(Padding::ZERO);
        let file_size = vec2(64.0, 30.0);
        file.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, file_size),
            color32(crate::theme::PANEL),
            4.0,
        );
        file.paint_rect_stroke(
            Rect::from_min_size(Pos2::ZERO, file_size),
            color32(crate::theme::GRID),
            1.0,
            4.0,
        );
        file.label_with_style(
            "FILE",
            UiTextStyle {
                font: UiFont {
                    size: 10.0,
                    family: UiFontFamily::Monospace,
                },
                color: UiColor::WHITE,
            },
        );
        file.set_min_size(file_size);
        let file_response = row.add_with_response(file, "top.file");
        if file_response.pressed() {
            state.ui.top_file_open = !state.ui.top_file_open;
        }

        let playing = state.runtime.playing;
        let play = icon_button(
            &mut row,
            "top.play",
            if playing { Icon::Pause } else { Icon::Play },
            playing,
        );
        if play.hovered() {
            notwig_ui::widgets::tooltip(&mut row, &play, if playing { "Pause" } else { "Play" });
        }
        if play.pressed() {
            state.ui.emit(if playing {
                UiIntent::Pause
            } else {
                UiIntent::Play
            });
        }
        let stop = icon_button(&mut row, "top.stop", Icon::Stop, false);
        if stop.hovered() {
            notwig_ui::widgets::tooltip(&mut row, &stop, "Stop");
        }
        if stop.pressed() {
            state.ui.emit(UiIntent::Stop);
        }
        let record = icon_button(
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
        let metronome = icon_button(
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
        let engine_gap = (width * 0.5 - 190.0 - left_used).max(8.0);
        row.spacer(vec2(engine_gap, 0.0));
        let mut engine = row.stack(Padding::ZERO);
        let engine_size = vec2(400.0, 30.0);
        engine.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, engine_size),
            color32(egui::Color32::from_rgb(16, 17, 21)),
            4.0,
        );
        let mut engine_row = engine.row(6.0, Padding::symmetric(8.0, 2.0));
        if cpu_widget(&mut engine_row, state.runtime.cpu_load.unwrap_or_default()).pressed() {
            state.ui.dsp_open = true;
        }
        engine_row.spacer(vec2(10.0, 0.0));
        let mut tempo = state.doc.meta.tempo_bpm;
        let tempo_response =
            notwig_ui::widgets::drag_value(&mut engine_row, "top.tempo", &mut tempo, 0.1);
        if tempo_response.dragged() {
            state.ui.emit(UiIntent::SetTempo(tempo));
        }
        engine_row.spacer(vec2(25.0, 0.0));
        let mut numerator = f64::from(state.doc.meta.time_sig_num);
        let numerator_response =
            notwig_ui::widgets::drag_value(&mut engine_row, "top.numerator", &mut numerator, 0.05);
        if numerator_response.dragged() {
            state.ui.emit(UiIntent::SetTimeSignature {
                numerator: (numerator.round() as u8).clamp(1, 32),
                denominator: state.doc.meta.time_sig_den,
            });
        }
        engine_row.label_with_style(
            "/",
            UiTextStyle {
                font: UiFont::monospace(11.0),
                color: color32(crate::theme::TEXT_MUTED),
            },
        );
        engine_row.spacer(vec2(30.0, 0.0));
        if engine_row
            .button_with_id("top.denominator", state.doc.meta.time_sig_den.to_string())
            .pressed()
        {
            let values = [1u8, 2, 4, 8, 16, 32];
            let current = state.doc.meta.time_sig_den;
            let index = values
                .iter()
                .position(|value| *value == current)
                .unwrap_or(2);
            state.ui.emit(UiIntent::SetTimeSignature {
                numerator: state.doc.meta.time_sig_num,
                denominator: values[(index + 1) % values.len()],
            });
        }
        if width > 800.0 {
            engine_row.label_with_style(
                crate::format_beats(
                    state.runtime.playhead,
                    state.doc.meta.bar_length(),
                    state.doc.meta.beat_length(),
                ),
                UiTextStyle {
                    font: UiFont::monospace(11.0),
                    color: blue(),
                },
            );
            engine_row.label_with_style(
                position_text(state.runtime.playhead, state.doc.meta.tempo_bpm),
                UiTextStyle {
                    font: UiFont::monospace(11.0),
                    color: blue(),
                },
            );
        }
        engine.add(engine_row);
        engine.set_min_size(engine_size);
        eprintln!(
            "TOPBAR row min={:?} engine min={:?}",
            row.min_rect(),
            engine.min_rect()
        );
        row.add(engine);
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
        Task::ready(Ok(()))
    }
}

/// Built-in status bar implementation.
pub struct CoreStatusBar;

impl StatusBarRegion for CoreStatusBar {
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        ui: &mut UiBuilder,
    ) -> Task<Result<(), ExtensionError>> {
        let width = ui.available_size().x;

        let theme = Theme::default();
        let size = vec2(width, 40.0);
        let mut bar = ui.stack(Padding::ZERO);
        bar.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, size),
            theme.panel_light,
            0.0,
        );
        let mut row = bar.row(6.0, Padding::symmetric(8.0, 8.0));

        let info = icon_button(&mut row, "status.info", Icon::Info, state.ui.show_info);
        if info.hovered() {
            notwig_ui::widgets::tooltip(&mut row, &info, "Show or hide the info panel");
        }
        if info.pressed() {
            state.ui.show_info = !state.ui.show_info;
        }
        vertical_separator(&mut row, 24.0);
        let device_open = state.ui.currently_opened == Some(OpenedEditor::DeviceEditor);
        let device = icon_button(&mut row, "status.device", Icon::Sliders, device_open);
        if device.hovered() {
            notwig_ui::widgets::tooltip(&mut row, &device, "Show or hide the device editor");
        }
        if device.pressed() {
            state.ui.toggle_device_editor();
        }
        let clip_open = matches!(
            state.ui.currently_opened,
            Some(OpenedEditor::ClipEditor | OpenedEditor::MidiEditor)
        );
        let clip = icon_button(&mut row, "status.clip", Icon::Clip, clip_open);
        if clip.hovered() {
            notwig_ui::widgets::tooltip(&mut row, &clip, "Show or hide the clip editor");
        }
        if clip.pressed() {
            state.ui.toggle_clip_editor(state.doc);
        }
        vertical_separator(&mut row, 24.0);
        let (action, id) = if device_open {
            ("Hide Device Editor", "status.hide_device")
        } else {
            ("Show Device Editor", "status.show_device")
        };
        let action_response = action_button(&mut row, id, action);
        if action_response.hovered() {
            notwig_ui::widgets::tooltip(&mut row, &action_response, action);
        }
        if action_response.pressed() {
            state.ui.toggle_device_editor();
        }

        bar.add(row);
        bar.set_min_size(size);
        ui.add(bar);
        Task::ready(Ok(()))
    }
}

/// Built-in command palette implementation.
pub struct CoreCommandPalette;

impl CommandPaletteRegion for CoreCommandPalette {
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        ui: &mut UiBuilder,
    ) -> Task<Result<(), ExtensionError>> {
        state
            .ui
            .command_palette_builder(ui, state.ctx, state.doc, state.runtime);
        Task::ready(Ok(()))
    }
}

/// Built-in modal windows implementation.
pub struct CoreWindows;

impl WindowsRegion for CoreWindows {
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        ui: &mut UiBuilder,
    ) -> Task<Result<(), ExtensionError>> {
        let theme = Theme::default();
        recovery_window(ui, state);
        device_browser_window(ui, state);
        let screen = state.ctx.screen_rect();
        draw_window(
            ui,
            state,
            "notifications",
            "Notifications",
            egui::Rect::from_min_size(
                egui::pos2(screen.center().x - 180.0, screen.top() + 120.0),
                vec2(360.0, 220.0),
            ),
            state.ui.show_notifications,
            |ui, state| {
                if state.ui.state.notifications.is_empty() {
                    ui.label_with_style(
                        "No notifications.",
                        UiTextStyle {
                            font: UiFont::proportional(12.0),
                            color: theme.text_muted,
                        },
                    );
                }
                for note in &state.ui.state.notifications {
                    ui.label_with_style(
                        note.message.clone(),
                        UiTextStyle {
                            font: UiFont::proportional(12.0),
                            color: theme.text,
                        },
                    );
                }
                if ui.button_with_id("notifications.clear", "Clear").pressed() {
                    state.ui.emit(UiIntent::ClearNotifications);
                }
                if ui.button_with_id("notifications.close", "Close").pressed() {
                    state.ui.show_notifications = false;
                }
            },
        );
        draw_window(
            ui,
            state,
            "help",
            "Keyboard & workflow",
            egui::Rect::from_min_size(
                egui::pos2(screen.center().x - 260.0, screen.top() + 60.0),
                vec2(520.0, 560.0),
            ),
            state.ui.show_help,
            |ui, state| {
                let mut help_scroll = state.ui.help_scroll;
                notwig_ui::widgets::scroll_area(ui, "help.scroll", &mut help_scroll, 470.0, |ui| {
                    ui.label_with_style(
                        "Command shortcuts reflect your current bindings; customize them in \
                         Settings -> Shortcuts.",
                        UiTextStyle {
                            font: UiFont::proportional(12.0),
                            color: theme.text_muted,
                        },
                    );
                    for category in crate::commands::CommandCategory::ALL {
                        ui.label_with_style(
                            category.label(),
                            UiTextStyle {
                                font: UiFont::proportional(11.0),
                                color: theme.text_muted,
                            },
                        );
                        for spec in crate::commands::COMMANDS
                            .iter()
                            .filter(|spec| spec.category == category)
                        {
                            ui.label_with_style(
                                format!(
                                    "{}  {} — {}",
                                    super::help::binding_label(&state.ui.shortcuts, spec.command),
                                    spec.label,
                                    spec.description
                                ),
                                UiTextStyle {
                                    font: UiFont::proportional(12.0),
                                    color: theme.text,
                                },
                            );
                        }
                    }
                    ui.separator();
                    ui.label_with_style(
                        "Mouse & workflow",
                        UiTextStyle {
                            font: UiFont::proportional(11.0),
                            color: theme.text_muted,
                        },
                    );
                    for (key, action) in [
                        ("Alt while dragging", "Bypass 1/16 snapping"),
                        ("Double-click empty lane", "Create 4-beat MIDI clip"),
                        ("Drag clip body / edges", "Move or trim clip"),
                        ("Right-click clip", "Mute, duplicate, delete"),
                        (
                            "Click ruler",
                            "Set play start (does not move the playhead while playing)",
                        ),
                        (
                            "Drag lower half of a lane",
                            "Select a time range across lanes (Shift bypasses snap)",
                        ),
                        ("Shift+drag ruler", "Set loop range"),
                        ("Middle-drag", "Pan timeline horizontally / zoom vertically"),
                        ("Pinch / two-finger swipe", "Zoom / pan the whole timeline"),
                        ("Drag audio file", "Import and place it on an audio track"),
                        (
                            "EQ band number",
                            "Drag gain/frequency; handle adjusts Q/frequency",
                        ),
                    ] {
                        ui.label_with_style(
                            format!("{key}: {action}"),
                            UiTextStyle {
                                font: UiFont::proportional(12.0),
                                color: theme.text_muted,
                            },
                        );
                    }
                });
                state.ui.help_scroll = help_scroll;
                if ui.button_with_id("help.close", "Close").pressed() {
                    state.ui.show_help = false;
                }
            },
        );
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
                let mut cards = ui.column(4.0, Padding::ZERO);
                for row in info_rows.chunks(3) {
                    let mut card_row = cards.row(4.0, Padding::ZERO);
                    for (label, value) in row {
                        let mut card = card_row.stack(Padding::same(6.0));
                        let size = vec2(180.0, 40.0);
                        card.paint_rect(
                            Rect::from_min_size(Pos2::ZERO, size),
                            Some(theme.panel),
                            Some((theme.grid, 1.0)),
                            3.0,
                        );
                        card.label_with_style(
                            (*label).to_owned(),
                            UiTextStyle {
                                font: UiFont::proportional(10.0),
                                color: theme.text_muted,
                            },
                        );
                        card.label_with_style(
                            value.clone(),
                            UiTextStyle {
                                font: UiFont::proportional(12.0),
                                color: theme.text,
                            },
                        );
                        card.set_min_size(size);
                        card_row.add(card);
                    }
                    cards.add(card_row);
                }
                ui.add(cards);
                if ui.button_with_id("dsp.close", "Close").pressed() {
                    state.ui.dsp_open = false;
                }
            },
        );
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
                use crate::intent::{ExportBitDepth, ExportFormat};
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
                let mut formats = ui.row(6.0, Padding::ZERO);
                for (format, label) in [
                    (ExportFormat::Wav, "WAV"),
                    (ExportFormat::Aiff, "AIFF"),
                    (ExportFormat::Flac, "FLAC"),
                    (ExportFormat::Mp3, "MP3"),
                    (ExportFormat::Ogg, "OGG"),
                ] {
                    if formats
                        .button_with_id(format!("render.format.{label}"), label)
                        .pressed()
                    {
                        state.ui.render_options.format = format;
                        if format == ExportFormat::Flac
                            && state.ui.render_options.bit_depth == ExportBitDepth::Float32
                        {
                            state.ui.render_options.bit_depth = ExportBitDepth::Int24;
                        }
                    }
                }
                ui.add(formats);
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
                    let mut depth_row = ui.row(6.0, Padding::ZERO);
                    for (depth, label) in depths {
                        if depth_row
                            .button_with_id(format!("render.depth.{label}"), *label)
                            .pressed()
                        {
                            state.ui.render_options.bit_depth = *depth;
                        }
                    }
                    ui.add(depth_row);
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
                        crate::widgets::format_beats(
                            state.ui.render_start,
                            bar_length,
                            beat_length
                        ),
                        crate::widgets::format_beats(state.ui.render_end, bar_length, beat_length)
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
                let mut actions = ui.row(8.0, Padding::ZERO);
                if state.ui.render_end > state.ui.render_start
                    && actions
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
                if actions
                    .button_with_id("render.cancel", "Cancel render")
                    .pressed()
                {
                    state.ui.emit(UiIntent::CancelRender);
                }
                if actions.button_with_id("render.close", "Close").pressed() {
                    state.ui.render_open = false;
                }
                ui.add(actions);
            },
        );
        let settings_closed = draw_window_closable(
            ui,
            state,
            "settings",
            "Settings",
            egui::Rect::from_min_size(
                egui::pos2(screen.center().x - 450.0, screen.top() + 40.0),
                vec2(900.0, 620.0),
            ),
            state.ui.settings_open,
            |ui, state| {
                if state
                    .ctx
                    .input(|input| input.key_pressed(egui::Key::Escape))
                {
                    state.ui.settings_open = false;
                    return;
                }
                let mut row = ui.row(14.0, Padding::ZERO);
                let mut nav = row.column(2.0, Padding::same(8.0));
                for category in [
                    crate::views::settings::SettingsCategory::Shortcuts,
                    crate::views::settings::SettingsCategory::Extensions,
                    crate::views::settings::SettingsCategory::Audio,
                ] {
                    let selected = state.ui.settings_category == category;
                    let label = settings_category_label(category);
                    if settings_nav_item(
                        &mut nav,
                        format!("settings.category.{label}"),
                        label,
                        selected,
                        theme,
                    )
                    .pressed()
                    {
                        state.ui.settings_category = category;
                    }
                }
                nav.set_min_size(vec2(236.0, 0.0));
                row.add(nav);
                let mut settings_scroll = state.ui.settings_scroll;
                notwig_ui::widgets::scroll_area(
                    &mut row,
                    "settings.content",
                    &mut settings_scroll,
                    540.0,
                    |area| {
                        let mut content = area.column(4.0, Padding::same(14.0));

                        match state.ui.settings_category {
                            crate::views::settings::SettingsCategory::Audio => {
                                state
                                    .ui
                                    .audio_settings_page_builder(&mut content, state.runtime);
                            }
                            crate::views::settings::SettingsCategory::Shortcuts => {
                                state.ui.capture_shortcut(state.ctx);
                                content.label_with_style(
                                    "Shortcuts",
                                    UiTextStyle {
                                        font: UiFont::proportional(16.0),
                                        color: theme.text,
                                    },
                                );
                                let mut filter = state.ui.shortcut_editor.filter.clone();
                                notwig_ui::widgets::text_edit_hint(
                                    &mut content,
                                    "settings.shortcuts.search",
                                    &mut filter,
                                    "Search commands",
                                );
                                state.ui.shortcut_editor.filter = filter;
                                let filter = state.ui.shortcut_editor.filter.to_lowercase();
                                let mut reset = false;
                                let mut begin_capture = None;
                                let mut cancel_capture = false;
                                let mut remove = None;
                                let mut scroll = state.ui.settings_scroll;
                                notwig_ui::widgets::scroll_area(
                                    &mut content,
                                    "settings.shortcuts.list",
                                    &mut scroll,
                                    470.0,
                                    |list| {
                                        for spec in crate::commands::COMMANDS {
                                            if !filter.is_empty()
                                                && !spec.label.to_lowercase().contains(&filter)
                                            {
                                                continue;
                                            }
                                            let mut row = list.row_centered(6.0, Padding::ZERO);
                                            row.label_with_style(
                                                spec.label,
                                                UiTextStyle {
                                                    font: UiFont::proportional(12.0),
                                                    color: theme.text,
                                                },
                                            );
                                            let capturing =
                                                state.ui.shortcut_editor.capture.as_deref()
                                                    == Some(spec.command.id());
                                            if capturing {
                                                row.label_with_style(
                                                    "Press keys…",
                                                    UiTextStyle {
                                                        font: UiFont::proportional(12.0),
                                                        color: theme.accent,
                                                    },
                                                );
                                                if row
                                                    .button_with_id(
                                                        format!(
                                                            "settings.shortcuts.cancel.{}",
                                                            spec.command.id()
                                                        ),
                                                        "Cancel",
                                                    )
                                                    .pressed()
                                                {
                                                    cancel_capture = true;
                                                }
                                            } else {
                                                let chords = state
                                                    .ui
                                                    .shortcuts
                                                    .bindings(spec.command)
                                                    .to_vec();
                                                if chords.is_empty() {
                                                    row.label_with_style(
                                                        "—",
                                                        UiTextStyle {
                                                            font: UiFont::proportional(12.0),
                                                            color: theme.text_muted,
                                                        },
                                                    );
                                                }
                                                for chord in chords {
                                                    if row
                                                        .button_with_id(
                                                            format!(
                                                                "settings.shortcuts.{}.{}",
                                                                spec.command.id(),
                                                                chord.label()
                                                            ),
                                                            chord.label(),
                                                        )
                                                        .pressed()
                                                    {
                                                        remove = Some((spec.command, chord));
                                                    }
                                                }
                                                if row
                                                    .button_with_id(
                                                        format!(
                                                            "settings.shortcuts.add.{}",
                                                            spec.command.id()
                                                        ),
                                                        "+",
                                                    )
                                                    .pressed()
                                                {
                                                    begin_capture = Some(spec.command);
                                                }
                                            }
                                            list.add(row);
                                        }
                                    },
                                );
                                state.ui.settings_scroll = scroll;
                                content.separator();
                                let mut actions = content.row(8.0, Padding::ZERO);
                                if actions
                                    .button_with_id("settings.shortcuts.reset", "Reset defaults")
                                    .pressed()
                                {
                                    reset = true;
                                }
                                content.add(actions);
                                if reset {
                                    state.ui.set_shortcuts(crate::Shortcuts::default());
                                }
                                if let Some(command) = begin_capture {
                                    state.ui.shortcut_editor.capture =
                                        Some(command.id().to_owned());
                                }
                                if cancel_capture {
                                    state.ui.shortcut_editor.capture = None;
                                }
                                if let Some((command, chord)) = remove {
                                    state.ui.shortcuts.remove(command, chord);
                                }
                            }
                            crate::views::settings::SettingsCategory::Extensions => {
                                content.label_with_style(
                                    "Extensions",
                                    UiTextStyle {
                                        font: UiFont::proportional(16.0),
                                        color: theme.text,
                                    },
                                );
                                if state.runtime.extensions.is_empty() {
                                    content.label_with_style(
                                        "No extensions installed.",
                                        UiTextStyle {
                                            font: UiFont::proportional(12.0),
                                            color: theme.text_muted,
                                        },
                                    );
                                }
                                let mut top_actions = content.row(6.0, Padding::ZERO);
                                if top_actions
                                    .button_with_id("settings.extensions.import", "Import .ZIP")
                                    .pressed()
                                {
                                    state.ui.emit(crate::intent::UiIntent::ImportExtensionZip);
                                }
                                if top_actions
                                    .button_with_id("settings.extensions.reload", "Reload")
                                    .pressed()
                                {
                                    state.ui.emit(crate::intent::UiIntent::ReloadExtensions);
                                }
                                if top_actions
                                    .button_with_id("settings.extensions.refresh", "Refresh index")
                                    .pressed()
                                {
                                    state
                                        .ui
                                        .emit(crate::intent::UiIntent::RefreshExtensionIndex);
                                }
                                content.add(top_actions);
                                content.separator();
                                content.label_with_style(
                                    "Extension indexes",
                                    UiTextStyle {
                                        font: UiFont::proportional(12.0),
                                        color: theme.text_muted,
                                    },
                                );
                                let indexes = state.runtime.extension_indexes.clone();
                                let mut remove_index = None;
                                for (index, url) in indexes.iter().enumerate() {
                                    let mut row = content.row(6.0, Padding::ZERO);
                                    row.label_with_style(
                                        url.clone(),
                                        UiTextStyle {
                                            font: UiFont::proportional(11.0),
                                            color: theme.text,
                                        },
                                    );
                                    if row
                                        .button_with_id(
                                            format!("settings.extensions.index.remove.{index}"),
                                            "Remove",
                                        )
                                        .pressed()
                                    {
                                        remove_index = Some(index);
                                    }
                                    content.add(row);
                                }
                                let mut input = state.ui.extension_index_input.clone();
                                notwig_ui::widgets::text_edit_hint(
                                    &mut content,
                                    "settings.extensions.index.input",
                                    &mut input,
                                    "Index URL",
                                );
                                state.ui.extension_index_input = input;
                                let mut add_index = false;
                                let mut refresh_index = false;
                                let mut index_actions = content.row(6.0, Padding::ZERO);
                                if index_actions
                                    .button_with_id("settings.extensions.index.add", "Add index")
                                    .pressed()
                                {
                                    add_index = true;
                                }
                                if index_actions
                                    .button_with_id("settings.extensions.index.refresh", "Refresh")
                                    .pressed()
                                {
                                    refresh_index = true;
                                }
                                content.add(index_actions);
                                for error in &state.runtime.extension_index_errors {
                                    content.label_with_style(
                                        error.clone(),
                                        UiTextStyle {
                                            font: UiFont::proportional(11.0),
                                            color: UiColor::rgb(240, 120, 110),
                                        },
                                    );
                                }
                                let mut next_indexes = indexes;
                                if let Some(index) = remove_index {
                                    next_indexes.remove(index);
                                    state.ui.emit(crate::intent::UiIntent::SetExtensionIndexes {
                                        indexes: next_indexes,
                                    });
                                } else if add_index {
                                    let url = state.ui.extension_index_input.trim().to_owned();
                                    if !url.is_empty() && !next_indexes.contains(&url) {
                                        next_indexes.push(url);
                                        state.ui.emit(
                                            crate::intent::UiIntent::SetExtensionIndexes {
                                                indexes: next_indexes,
                                            },
                                        );
                                        state.ui.extension_index_input.clear();
                                    }
                                }
                                if refresh_index {
                                    state
                                        .ui
                                        .emit(crate::intent::UiIntent::RefreshExtensionIndex);
                                }
                                content.separator();
                                if state.runtime.extension_index_loading {
                                    content.label_with_style(
                                        "Loading extension index…",
                                        UiTextStyle {
                                            font: UiFont::proportional(11.0),
                                            color: theme.text_muted,
                                        },
                                    );
                                }
                                if let Some(error) = &state.runtime.extensions_error {
                                    content.label_with_style(
                                        error.clone(),
                                        UiTextStyle {
                                            font: UiFont::proportional(11.0),
                                            color: UiColor::rgb(240, 120, 110),
                                        },
                                    );
                                }
                                if state.runtime.extensions.is_empty() {
                                    content.label_with_style(
                                        "No extensions installed.",
                                        UiTextStyle {
                                            font: UiFont::proportional(11.0),
                                            color: theme.text_muted,
                                        },
                                    );
                                }
                                let available_count = state
                                    .runtime
                                    .extensions
                                    .iter()
                                    .filter(|extension| {
                                        matches!(
                                            extension.status,
                                            crate::runtime::ExtensionStatusView::Discovered
                                        )
                                    })
                                    .count();
                                let installed_count = state
                                    .runtime
                                    .extensions
                                    .iter()
                                    .filter(|extension| extension.installed_hash.is_some())
                                    .count();
                                let mut filters = content.row(6.0, Padding::ZERO);
                                for (index, label, count) in [
                                    (0u8, "All", state.runtime.extensions.len()),
                                    (1, "Available", available_count),
                                    (2, "Installed", installed_count),
                                ] {
                                    let text = if state.ui.extension_filter == index {
                                        format!("{label} ({count}) ·")
                                    } else {
                                        format!("{label} ({count})")
                                    };
                                    if filters
                                        .button_with_id(
                                            format!("settings.extensions.filter.{index}"),
                                            text,
                                        )
                                        .pressed()
                                    {
                                        state.ui.extension_filter = index;
                                    }
                                }
                                content.add(filters);
                                let filter = state.ui.extension_filter;
                                for extension in
                                    state
                                        .runtime
                                        .extensions
                                        .iter()
                                        .filter(|extension| match filter {
                                            1 => matches!(
                                                extension.status,
                                                crate::runtime::ExtensionStatusView::Discovered
                                            ),
                                            2 => extension.installed_hash.is_some(),
                                            _ => true,
                                        })
                                {
                                    content.label_with_style(
                                        format!(
                                            "{} · {} · v{} · {} device(s) · {:?}",
                                            extension.name,
                                            extension.vendor,
                                            extension.version,
                                            extension.device_count,
                                            extension.status
                                        ),
                                        UiTextStyle {
                                            font: UiFont::proportional(12.0),
                                            color: theme.text,
                                        },
                                    );
                                    if !extension.targets.is_empty() {
                                        content.label_with_style(
                                            format!("Targets: {}", extension.targets.join(", ")),
                                            UiTextStyle {
                                                font: UiFont::proportional(10.0),
                                                color: theme.text_muted,
                                            },
                                        );
                                    }
                                    if let Some(description) = &extension.description {
                                        content.label_with_style(
                                            description.clone(),
                                            UiTextStyle {
                                                font: UiFont::proportional(11.0),
                                                color: theme.text_muted,
                                            },
                                        );
                                    }
                                    if let Some(error) = &extension.error {
                                        content.label_with_style(
                                            error.clone(),
                                            UiTextStyle {
                                                font: UiFont::proportional(11.0),
                                                color: UiColor::rgb(240, 120, 110),
                                            },
                                        );
                                    }
                                    let mut actions = content.row(6.0, Padding::ZERO);
                                    if actions
                                        .button_with_id(
                                            format!("settings.extensions.toggle.{}", extension.id),
                                            if extension.enabled {
                                                "Disable"
                                            } else {
                                                "Enable"
                                            },
                                        )
                                        .pressed()
                                    {
                                        state.ui.emit(
                                            crate::intent::UiIntent::SetExtensionEnabled {
                                                id: extension.id.clone(),
                                                enabled: !extension.enabled,
                                            },
                                        );
                                    }
                                    if actions
                                        .button_with_id(
                                            format!("settings.extensions.reload.{}", extension.id),
                                            "Reload",
                                        )
                                        .pressed()
                                    {
                                        state.ui.emit(crate::intent::UiIntent::ReloadExtensions);
                                    }
                                    if extension.installed_hash.is_some()
                                        && actions
                                            .button_with_id(
                                                format!(
                                                    "settings.extensions.uninstall.{}",
                                                    extension.id
                                                ),
                                                "Uninstall",
                                            )
                                            .pressed()
                                    {
                                        state.ui.emit(
                                            crate::intent::UiIntent::UninstallExtension {
                                                id: extension.id.clone(),
                                            },
                                        );
                                    }
                                    content.add(actions);
                                    content.separator();
                                }
                            }
                        }
                        area.add(content);
                    },
                );
                state.ui.settings_scroll = settings_scroll;
                ui.add(row);
                if ui.button_with_id("settings.close", "Close").pressed() {
                    state.ui.settings_open = false;
                }
            },
        );
        if settings_closed {
            state.ui.settings_open = false;
        }
        if let Some(picker) = state.runtime.project_picker.clone() {
            if picker.epoch != state.ui.project_picker_epoch {
                state.ui.project_picker_epoch = picker.epoch;
                state
                    .ui
                    .project_picker_name
                    .clone_from(&picker.suggested_name);
                state.ui.project_picker_confirm_overwrite = false;
            }
            let title = match picker.action {
                crate::runtime::ProjectPickerAction::Open => "Open Project",
                crate::runtime::ProjectPickerAction::SaveAs => "Save As",
            };
            let projects = picker.projects.clone();
            draw_window(
                ui,
                state,
                "project-picker",
                title,
                egui::Rect::from_min_size(
                    egui::pos2(screen.center().x - 190.0, screen.top() + 100.0),
                    vec2(380.0, 300.0),
                ),
                true,
                |ui, state| {
                    if picker.loading {
                        ui.label_with_style(
                            "Loading projects…",
                            UiTextStyle {
                                font: UiFont::proportional(12.0),
                                color: theme.text_muted,
                            },
                        );
                    }
                    if let Some(error) = &picker.error {
                        ui.label_with_style(
                            error.clone(),
                            UiTextStyle {
                                font: UiFont::proportional(12.0),
                                color: UiColor::rgb(240, 120, 110),
                            },
                        );
                    }
                    if projects.is_empty() {
                        if !picker.loading && picker.error.is_none() {
                            ui.label_with_style(
                                "No saved browser projects yet.",
                                UiTextStyle {
                                    font: UiFont::proportional(12.0),
                                    color: theme.text_muted,
                                },
                            );
                        }
                    } else {
                        ui.label_with_style(
                            "Projects",
                            UiTextStyle {
                                font: UiFont::proportional(12.0),
                                color: theme.text_muted,
                            },
                        );
                        let mut scroll = state.ui.project_picker_scroll;
                        notwig_ui::widgets::scroll_area(
                            ui,
                            "project-picker.list",
                            &mut scroll,
                            240.0,
                            |list| {
                                for name in &projects {
                                    let selected = picker.action
                                        == crate::runtime::ProjectPickerAction::SaveAs
                                        && *name == state.ui.project_picker_name;
                                    let label = if selected {
                                        format!("> {name}")
                                    } else {
                                        name.clone()
                                    };
                                    if list
                                        .button_with_id(
                                            format!("project-picker.project.{name}"),
                                            label,
                                        )
                                        .pressed()
                                    {
                                        match picker.action {
                                            crate::runtime::ProjectPickerAction::Open => {
                                                state
                                                    .ui
                                                    .emit(UiIntent::OpenProjectNamed(name.clone()));
                                            }
                                            crate::runtime::ProjectPickerAction::SaveAs => {
                                                state.ui.project_picker_name.clone_from(name);
                                                state.ui.project_picker_confirm_overwrite = false;
                                            }
                                        }
                                    }
                                }
                            },
                        );
                        state.ui.project_picker_scroll = scroll;
                    }
                    if picker.action == crate::runtime::ProjectPickerAction::SaveAs {
                        ui.separator();
                        ui.label_with_style(
                            "Project name",
                            UiTextStyle {
                                font: UiFont::proportional(12.0),
                                color: theme.text,
                            },
                        );
                        notwig_ui::widgets::text_edit(
                            ui,
                            "project-picker.name",
                            &mut state.ui.project_picker_name,
                        );
                        let name = state.ui.project_picker_name.trim().to_owned();
                        let exists = projects.iter().any(|project| project == &name);
                        if exists {
                            ui.label_with_style(
                                "A project with this name already exists.",
                                UiTextStyle {
                                    font: UiFont::proportional(11.0),
                                    color: theme.accent,
                                },
                            );
                        }
                        let mut row = ui.row(6.0, Padding::ZERO);
                        if state.ui.project_picker_confirm_overwrite {
                            if row
                                .button_with_id("project-picker.overwrite", "Overwrite")
                                .pressed()
                            {
                                state.ui.emit(UiIntent::SaveProjectNamed(name.clone()));
                            }
                            if row
                                .button_with_id("project-picker.cancel-overwrite", "Cancel")
                                .pressed()
                            {
                                state.ui.project_picker_confirm_overwrite = false;
                            }
                        } else if !name.is_empty()
                            && !picker.loading
                            && row.button_with_id("project-picker.save", "Save").pressed()
                        {
                            if exists {
                                state.ui.project_picker_confirm_overwrite = true;
                            } else {
                                state.ui.emit(UiIntent::SaveProjectNamed(name.clone()));
                            }
                        }
                        ui.add(row);
                    }
                    if ui
                        .button_with_id("project-picker.cancel", "Cancel")
                        .pressed()
                    {
                        state.ui.emit(UiIntent::CancelProjectPicker);
                    }
                },
            );
        }
        Task::ready(Ok(()))
    }
}
