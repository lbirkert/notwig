//! Builder-based shell region.

use std::sync::Arc;

use egui::emath::{Pos2, Rect, vec2};
use notwig_ext_api::{ExtensionError, Task, UiBuilder};
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiColor, UiFont, UiFontFamily, UiTextStyle};

use crate::intent::UiIntent;
use crate::regions::{
    ArrangerRegion, AudioEditorBottomPanelRegion, AutomationEditorRegion, DeviceEditorRegion,
    MidiEditorBottomPanelRegion, ShellRegion, SidebarRegion,
};
use crate::state::OpenedEditor;
use crate::ui_state::CoreUiState;
use crate::{Icon, NotwigUi};

const APP_BAR_HEIGHT: f32 = 28.0;
const TOP_BAR_HEIGHT: f32 = 34.0;
const STATUS_BAR_HEIGHT: f32 = 40.0;
const AUDIO_EDITOR_HEIGHT: f32 = 200.0;
const DEVICE_EDITOR_HEIGHT: f32 = 240.0;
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
        }
    }
}

impl ShellRegion for BuilderShellRegion {
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        mut ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>> {
        let available = ui.available_size();
        app_bar(&mut ui, state, available.x);
        top_bar(&mut ui, state, available.x);
        let body_height =
            (available.y - APP_BAR_HEIGHT - TOP_BAR_HEIGHT - STATUS_BAR_HEIGHT).max(0.0);
        if let Some(sidebar) = self.sidebar.clone() {
            let mut row = ui.row(0.0, Padding::ZERO);
            let sidebar_ui = row.child_sized(vec2(SIDEBAR_WIDTH, body_height));
            let sidebar_ui = match notwig_ext_api::block_on(sidebar.draw(state, sidebar_ui)) {
                Ok(sidebar_ui) => sidebar_ui,
                Err(_error) => row.child_at(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(SIDEBAR_WIDTH, body_height),
                )),
            };
            row.add(sidebar_ui);
            let main_width = (available.x - SIDEBAR_WIDTH).max(1.0);
            let mut main = row.column(0.0, Padding::ZERO);
            let device_open =
                state.ui.currently_opened == Some(crate::state::OpenedEditor::DeviceEditor);
            let automation_open = state.ui.currently_opened
                == Some(crate::state::OpenedEditor::AutomationEditor)
                && state.ui.automation_editor.is_some();
            let audio_open = state.ui.clip_editor.is_some() && !device_open;
            let midi_open = state.ui.midi_editor.is_some() && !audio_open && !device_open;
            let extension_panel = state.ui.extension_bottom_panel.clone();
            let extension_height = if extension_panel.is_some() {
                EXTENSION_PANEL_HEIGHT.min(body_height)
            } else {
                0.0
            };
            let editor_height = if device_open {
                DEVICE_EDITOR_HEIGHT.min(body_height - extension_height)
            } else if automation_open || audio_open || midi_open {
                AUDIO_EDITOR_HEIGHT.min(body_height - extension_height)
            } else {
                0.0
            };
            let arranger_height = (body_height - editor_height - extension_height).max(0.0);
            if let Some(arranger) = self.arranger.clone() {
                let arranger_ui = main.child_sized(vec2(main_width, arranger_height));
                let arranger_ui = match notwig_ext_api::block_on(arranger.draw(state, arranger_ui))
                {
                    Ok(arranger_ui) => arranger_ui,
                    Err(_error) => main.child_at(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        vec2(main_width, arranger_height),
                    )),
                };
                main.add(arranger_ui);
                if editor_height > 0.0 {
                    let editor_ui = if let Some(automation_editor) = self.automation_editor.clone()
                        && automation_open
                    {
                        let editor_ui = main.child_sized(vec2(main_width, editor_height));
                        match notwig_ext_api::block_on(automation_editor.draw(state, editor_ui)) {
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
                        match notwig_ext_api::block_on(device_editor.draw(state, editor_ui)) {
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
                        match notwig_ext_api::block_on(audio_editor.draw(state, editor_ui)) {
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
                        match notwig_ext_api::block_on(midi_editor.draw(state, editor_ui)) {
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
            }
            row.add(main);
            ui.add(row);
        } else if let Some(arranger) = self.arranger.clone() {
            let arranger_ui = ui.child_sized(vec2(available.x, body_height));
            let arranger_ui = match notwig_ext_api::block_on(arranger.draw(state, arranger_ui)) {
                Ok(arranger_ui) => arranger_ui,
                Err(_error) => ui.child_at(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(available.x, body_height),
                )),
            };
            ui.add(arranger_ui);
        }
        status_bar(&mut ui, state, available.x);
        state
            .ui
            .command_palette_builder(&mut ui, state.ctx, state.doc, state.runtime);
        overlays(&mut ui, state);
        windows(&mut ui, state);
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
        state.ui.emit(UiIntent::CloseProject);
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

fn position_text(time: notwig_core::TimeMus, tempo_bpm: f64) -> String {
    let seconds = (time.as_f64() * 60.0 / tempo_bpm.max(1.0)).max(0.0);
    let minutes = (seconds / 60.0).floor() as u64;
    let seconds = seconds % 60.0;
    format!("{minutes}:{seconds:06.3}")
}

fn blue() -> UiColor {
    UiColor::rgb(104, 164, 236)
}

fn top_bar(ui: &mut UiBuilder, state: &mut CoreUiState<'_>, width: f32) {
    let size = vec2(width, TOP_BAR_HEIGHT);
    let mut bar = ui.stack(Padding::ZERO);
    bar.rect_filled(
        Rect::from_min_size(Pos2::ZERO, size),
        color32(crate::theme::PANEL_LIGHT),
        0.0,
    );
    let mut row = bar.row(4.0, Padding::symmetric(8.0, 2.0));

    let mut file = row.stack(Padding::ZERO);
    let file_size = vec2(64.0, 30.0);
    file.rect_filled(
        Rect::from_min_size(Pos2::ZERO, file_size),
        color32(crate::theme::PANEL),
        4.0,
    );
    file.rect_stroke(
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
    let file_response = row.add_with_response(file, "top.file");
    if file_response.pressed() {
        state.ui.top_file_open = !state.ui.top_file_open;
    }

    let playing = state.runtime.playing;
    if icon_button(
        &mut row,
        "top.play",
        if playing { Icon::Pause } else { Icon::Play },
        playing,
    )
    .pressed()
    {
        state.ui.emit(if playing {
            UiIntent::Pause
        } else {
            UiIntent::Play
        });
    }
    if icon_button(&mut row, "top.stop", Icon::Stop, false).pressed() {
        state.ui.emit(UiIntent::Stop);
    }
    if icon_button(
        &mut row,
        "top.record",
        Icon::Record,
        state.doc.transport.recording,
    )
    .pressed()
    {
        state.ui.emit(UiIntent::ToggleRecord);
    }
    if icon_button(
        &mut row,
        "top.loop",
        Icon::Loop,
        state.doc.transport.loop_enabled,
    )
    .pressed()
    {
        state.ui.emit(UiIntent::ToggleLoop);
    }
    if icon_button(
        &mut row,
        "top.metronome",
        Icon::Metronome,
        state.doc.transport.metronome_enabled,
    )
    .pressed()
    {
        state.ui.emit(UiIntent::ToggleMetronome);
    }

    row.spacer(vec2(8.0, 0.0));
    let mut engine = row.stack(Padding::ZERO);
    let engine_size = vec2(400.0, 30.0);
    engine.rect_filled(
        Rect::from_min_size(Pos2::ZERO, engine_size),
        color32(egui::Color32::from_rgb(16, 17, 21)),
        4.0,
    );
    let mut engine_row = engine.row(6.0, Padding::symmetric(8.0, 2.0));
    let cpu = state.runtime.cpu_load.unwrap_or_default();
    if engine_row
        .button_with_id("top.cpu", format!("CPU {cpu:.0}%"))
        .pressed()
    {
        state.ui.dsp_open = true;
    }
    let mut tempo = state.doc.meta.tempo_bpm;
    let tempo_response =
        notwig_ui::widgets::drag_value(&mut engine_row, "top.tempo", &mut tempo, 0.1);
    if tempo_response.dragged() {
        state.ui.emit(UiIntent::SetTempo(tempo));
    }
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
    engine.add(engine_row);
    row.add(engine);
    bar.add(row);
    ui.add(bar);

    if state.ui.top_file_open {
        if ui.input().key_escape {
            state.ui.top_file_open = false;
        } else {
            file_menu(ui, state, file_response.rect);
        }
    }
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
    list.rect_filled(
        Rect::from_min_size(Pos2::ZERO, rect.size()),
        color32(crate::theme::PANEL),
        4.0,
    );
    list.rect_stroke(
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
    panel.rect_filled(background, fill, 4.0);
    panel.rect_stroke(background, stroke, 1.0, 4.0);
    panel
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
        let rect = Rect::from_min_size(
            egui::pos2(screen.right() - 312.0, screen.top() + offset),
            vec2(300.0, 40.0),
        );
        offset += 46.0;
        let mut panel = panel_child(ui, rect, theme.panel_light, color);
        let mut row = panel.row(8.0, Padding::symmetric(10.0, 8.0));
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
        panel.add(row);
        ui.overlay(panel, rect);
    }

    if let Some(progress) = state.ui.render_progress {
        let rect = Rect::from_min_size(
            egui::pos2(screen.right() - 272.0, screen.top() + 12.0),
            vec2(260.0, 84.0),
        );
        let mut panel = panel_child(ui, rect, theme.panel_light, theme.grid_strong);
        let mut column = panel.column(6.0, Padding::same(10.0));
        column.label_with_style(
            "Rendering mixdown",
            UiTextStyle {
                font: UiFont::proportional(13.0),
                color: theme.text,
            },
        );
        let mut bar = column.stack(Padding::ZERO);
        let bar_size = vec2(240.0, 8.0);
        bar.rect_filled(Rect::from_min_size(Pos2::ZERO, bar_size), theme.grid, 4.0);
        bar.rect_filled(
            Rect::from_min_size(Pos2::ZERO, vec2(240.0 * progress.clamp(0.0, 1.0), 8.0)),
            theme.accent,
            4.0,
        );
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
        let rect = Rect::from_min_size(
            egui::pos2(screen.center().x - 300.0, screen.top() + 54.0),
            vec2(600.0, 44.0),
        );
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
        let rect = Rect::from_min_size(
            egui::pos2(screen.center().x - 320.0, screen.top() + 54.0),
            vec2(640.0, 72.0),
        );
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

fn windows(ui: &mut UiBuilder, state: &mut CoreUiState<'_>) {
    let theme = Theme::default();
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
        "Help",
        egui::Rect::from_min_size(
            egui::pos2(screen.center().x - 180.0, screen.top() + 120.0),
            vec2(360.0, 220.0),
        ),
        state.ui.show_help,
        |ui, state| {
            ui.label_with_style(
                "Notwig help: use the command palette (Ctrl/Cmd+K) to search commands.",
                UiTextStyle {
                    font: UiFont::proportional(12.0),
                    color: theme.text,
                },
            );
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
            egui::pos2(screen.center().x - 200.0, screen.top() + 100.0),
            vec2(400.0, 260.0),
        ),
        state.ui.dsp_open,
        |ui, state| {
            ui.label_with_style(
                format!(
                    "Sample rate: {}\nBlock size: {}\nCPU load: {:.1}%",
                    state.runtime.dsp.sample_rate,
                    state.runtime.dsp.block_size,
                    state.runtime.cpu_load.unwrap_or_default()
                ),
                UiTextStyle {
                    font: UiFont::proportional(12.0),
                    color: theme.text,
                },
            );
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
            egui::pos2(screen.center().x - 220.0, screen.top() + 100.0),
            vec2(440.0, 260.0),
        ),
        state.ui.render_open,
        |ui, state| {
            ui.label_with_style(
                format!(
                    "Range: {:.2}–{:.2} beats",
                    state.ui.render_start.as_f64(),
                    state.ui.render_end.as_f64()
                ),
                UiTextStyle {
                    font: UiFont::proportional(12.0),
                    color: theme.text,
                },
            );
            if ui.button_with_id("render.cancel", "Cancel").pressed() {
                state.ui.emit(UiIntent::CancelRender);
            }
            if ui.button_with_id("render.close", "Close").pressed() {
                state.ui.render_open = false;
            }
        },
    );
    draw_window(
        ui,
        state,
        "settings",
        "Settings",
        egui::Rect::from_min_size(
            egui::pos2(screen.center().x - 260.0, screen.top() + 80.0),
            vec2(520.0, 320.0),
        ),
        state.ui.settings_open,
        |ui, state| {
            ui.label_with_style(
                format!("Category: {:?}", state.ui.settings_category),
                UiTextStyle {
                    font: UiFont::proportional(12.0),
                    color: theme.text,
                },
            );
            if ui.button_with_id("settings.close", "Close").pressed() {
                state.ui.settings_open = false;
            }
        },
    );
    if let Some(picker) = state.runtime.project_picker.clone() {
        let title = match picker.action {
            crate::runtime::ProjectPickerAction::Open => "Open Project",
            crate::runtime::ProjectPickerAction::SaveAs => "Save As",
        };
        draw_window(
            ui,
            state,
            "project-picker",
            title,
            egui::Rect::from_min_size(
                egui::pos2(screen.center().x - 180.0, screen.top() + 120.0),
                vec2(360.0, 220.0),
            ),
            true,
            |ui, _state| {
                ui.label_with_style(
                    format!("Suggested name: {}", picker.suggested_name),
                    UiTextStyle {
                        font: UiFont::proportional(12.0),
                        color: theme.text,
                    },
                );
            },
        );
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
        let response =
            notwig_ui::widgets::text_edit(ui, "device.browser.search", &mut browser.search);
        if browser.focus_search {
            ui.request_focus("device.browser.search");
            browser.focus_search = false;
        }
        if response.pressed() {
            browser.selected = 0;
        }
        ui.separator();
        let needle = browser.search.to_lowercase();
        let matches = |choice: &BrowserChoice| {
            needle.is_empty()
                || choice.name.to_lowercase().contains(&needle)
                || choice.type_id.to_lowercase().contains(&needle)
        };
        let mut rows = ui.column(2.0, Padding::ZERO);
        let mut section = |rows: &mut UiBuilder, label: &str, entries: &[BrowserChoice]| {
            let filtered = entries
                .iter()
                .filter(|choice| matches(choice))
                .collect::<Vec<_>>();
            if filtered.is_empty() {
                return;
            }
            rows.label_with_style(
                label,
                UiTextStyle {
                    font: UiFont::proportional(10.0),
                    color: theme.text_muted,
                },
            );
            for choice in filtered {
                let tag = match choice.category {
                    BrowserCategory::Stock => "",
                    BrowserCategory::Extension => "EXT",
                    BrowserCategory::Plugin => "PLUGIN",
                };
                let label = if tag.is_empty() {
                    choice.name.clone()
                } else {
                    format!("{}  ·  {tag}", choice.name)
                };
                if rows
                    .button_with_id(format!("device.browser.{}", choice.type_id), label)
                    .pressed()
                {
                    chosen = Some(choice.clone());
                }
            }
        };
        section(&mut rows, "STOCK", &stock);
        section(&mut rows, "EXTENSIONS", &extensions);
        section(&mut rows, "PLUGINS", &plugins);
        ui.add(rows);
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
