//! Exact host drawing for the shell chrome panes, invoked through extension points.

use egui::emath::{Pos2, Rect, Vec2, vec2};
use notwig_ext_core::core_ui_state;
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiColor, UiFont, UiFontFamily, UiTextStyle};
use teilbar_ui::UiBuilder;

use crate::shell::intent::UiIntent;
use crate::shell::ui_state::CoreUiState;
use crate::shell::widgets::icons::Icon;
use crate::shell_region::{
    APP_BAR_HEIGHT, TOP_BAR_HEIGHT, device_browser_window, draw_window, draw_window_closable,
    recovery_window,
};
use crate::shell_region::{settings_category_label, settings_nav_item};
use crate::state::OpenedEditor;

fn icon_style(theme: Theme, selected: bool) -> UiTextStyle {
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

fn icon_button(ui: &mut UiBuilder, id: &str, icon: Icon, selected: bool) -> notwig_ui::Response {
    icon_button_sized(ui, id, icon, selected, vec2(30.0, 24.0), false)
}

fn top_icon_button(
    ui: &mut UiBuilder,
    id: &str,
    icon: Icon,
    selected: bool,
) -> notwig_ui::Response {
    icon_button_sized(ui, id, icon, selected, vec2(30.0, 24.0), true)
}

fn icon_button_sized(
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
    let label_rect = Rect::from_min_size(response.rect.min + vec2(0.0, 6.0), size);
    let mut label = ui.stack(Padding::ZERO);
    label.label_centered(icon.glyph().to_string(), icon_style(theme, selected), size);
    ui.overlay(label, label_rect);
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

fn color32(color: egui::Color32) -> UiColor {
    UiColor::rgba(color.r(), color.g(), color.b(), color.a())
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

fn project_display_name(
    doc: &notwig_core::ProjectDoc,
    runtime: &crate::shell::RuntimeView,
) -> String {
    runtime
        .bundle_path
        .as_ref()
        .and_then(|path| path.file_stem())
        .and_then(|stem| stem.to_str())
        .filter(|stem| !stem.is_empty())
        .map_or_else(|| doc.meta.name.clone(), str::to_owned)
}

/// Exact drawing for the appbar pane.
pub(crate) struct AppBarDrawer;

impl AppBarDrawer {
    pub(crate) fn draw(ui: &mut UiBuilder) {
        core_ui_state::<CoreUiState<'_>, _>(|state| {
            let width = ui.available_size().x;

            let size = vec2(width, APP_BAR_HEIGHT);
            let mut bar = ui.stack(Padding::ZERO);
            bar.paint_rect_filled(
                Rect::from_min_size(Pos2::ZERO, size),
                color32(crate::shell::theme::APP_BAR),
                0.0,
            );
            let mut row = bar.row(6.0, Padding::new(10.0, 10.0, 5.0, 5.0));
            // macOS reserves the leading strip for native window buttons.
            if cfg!(target_os = "macos") && !cfg!(target_arch = "wasm32") {
                row.spacer(vec2(68.0, 0.0));
            }
            let name = project_display_name(state.doc, state.runtime);
            let dirty = if state.runtime.dirty { "*" } else { "" };
            let label = format!("{name}{dirty}");
            let text_style = UiTextStyle {
                font: UiFont::proportional(11.0),
                color: color32(crate::shell::theme::TEXT_PRIMARY),
            };
            let text_width = row.measure_text(&label, &text_style, f32::INFINITY).x;
            let card_width = (text_width + 12.0 + 16.0 + 4.0).clamp(80.0, 240.0);
            let card_size = vec2(card_width, 18.0);
            let mut project = row.stack(Padding::ZERO);
            let project_hover = project.input().pointer_pos.is_some_and(|pointer| {
                Rect::from_min_size(Pos2::ZERO, card_size).contains(pointer)
            });
            project.paint_rect_filled(
                Rect::from_min_size(Pos2::ZERO, card_size),
                if project_hover {
                    color32(crate::shell::theme::GRID)
                } else {
                    color32(crate::shell::theme::APP_BAR_CARD)
                },
                5.0,
            );
            project.paint_rect_stroke(
                Rect::from_min_size(Pos2::ZERO, card_size),
                color32(crate::shell::theme::GRID_STRONG),
                1.0,
                5.0,
            );
            project.label_with_style(label, text_style);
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
            let close_rect = Rect::from_min_size(
                Pos2::new(
                    project_response.rect.right() - 18.0,
                    project_response.rect.top() + 1.0,
                ),
                vec2(16.0, 16.0),
            );
            let close_point = row
                .input()
                .pointer_pos
                .is_some_and(|pointer| close_rect.contains(pointer));
            let mut close = row.stack(Padding::ZERO);
            if close_point {
                close.paint_rect_filled(
                    Rect::from_min_size(Pos2::ZERO, close_rect.size()),
                    color32(crate::shell::theme::GRID_STRONG),
                    3.0,
                );
            }
            close.label_centered(
                Icon::Close.glyph().to_string(),
                UiTextStyle {
                    font: UiFont::monospace(10.0),
                    color: if close_point {
                        color32(crate::shell::theme::TEXT_PRIMARY)
                    } else {
                        color32(crate::shell::theme::TEXT_MUTED)
                    },
                },
                close_rect.size(),
            );
            let close = row.overlay_with_response(close, close_rect, "app.close");
            if close.hovered() {
                notwig_ui::widgets::tooltip(&mut row, &close, "Close project");
            }
            if close.pressed() {
                state.ui.emit(UiIntent::CloseProject);
            }
            let title_style = UiTextStyle {
                font: UiFont {
                    family: UiFontFamily::Name("Geist Black".into()),
                    size: 14.0,
                },
                color: color32(crate::shell::theme::TEXT_PRIMARY),
            };
            let title_width = row.measure_text("NOTWIG", &title_style, f32::INFINITY).x;
            let mark_width = 14.0;
            let centered_start = width * 0.5 - (mark_width + 6.0 + title_width) * 0.5;
            let gap = (centered_start - 10.0 - card_width).max(0.0);
            row.spacer(vec2(gap, 0.0));
            let mut brand = row.stack(Padding::new(0.0, 0.0, 2.0, 0.0));
            let mark = vec2(14.0, 14.0);
            brand.paint_rect_filled(
                Rect::from_min_size(Pos2::ZERO, mark),
                UiColor::rgb(255, 255, 255),
                3.0,
            );
            // The baseline mark is a solid square with no glyph.
            brand.set_min_size(mark);
            row.add(brand);
            row.label_with_style("NOTWIG", title_style);
            bar.paint_rect_filled(
                Rect::from_min_size(Pos2::new(0.0, size.y - 1.0), vec2(width, 1.0)),
                UiColor::rgb(60, 60, 60),
                0.0,
            );
            bar.add(row);
            bar.set_min_size(size);
            ui.add(bar);
        });
    }
}

/// Exact drawing for the topbar pane.
pub(crate) struct TopBarDrawer;

impl TopBarDrawer {
    pub(crate) fn draw(ui: &mut UiBuilder) {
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
            let numerator_response = notwig_ui::widgets::drag_value(
                &mut engine_row,
                "top.numerator",
                &mut numerator,
                0.05,
            );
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
                    color: color32(crate::shell::theme::TEXT_MUTED),
                },
            );
            engine_row.spacer(vec2(36.0, 0.0));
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
                &mut engine_row,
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
            vertical_separator(&mut engine_row, 16.0);
            let mut readouts = engine_row.column(0.0, Padding::ZERO);
            let readout_style = UiTextStyle {
                font: UiFont::monospace(11.0),
                color: blue(),
            };
            readouts.label_with_style(
                crate::shell::format_beats(
                    state.runtime.playhead,
                    state.doc.meta.bar_length(),
                    state.doc.meta.beat_length(),
                ),
                readout_style.clone(),
            );
            readouts.label_with_style(
                position_text(state.runtime.playhead, state.doc.meta.tempo_bpm),
                readout_style,
            );
            engine_row.add(readouts);
            vertical_separator(&mut engine_row, 16.0);
            engine.add(engine_row);
            engine.set_min_size(engine_size);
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
        });
    }
}

/// Exact drawing for the statusbar pane.
pub(crate) struct StatusBarDrawer;

impl StatusBarDrawer {
    pub(crate) fn draw(ui: &mut UiBuilder) {
        core_ui_state::<CoreUiState<'_>, _>(|state| {
            let width = ui.available_size().x;

            let theme = Theme::default();
            let size = vec2(width, 40.0);
            let mut bar = ui.stack(Padding::ZERO);
            bar.paint_rect_filled(
                Rect::from_min_size(Pos2::ZERO, size),
                theme.panel_light,
                0.0,
            );
            bar.paint_rect_filled(
                Rect::from_min_size(Pos2::ZERO, vec2(width, 1.0)),
                UiColor::rgb(60, 60, 60),
                0.0,
            );
            let mut row = bar.row(6.0, Padding::symmetric(8.0, 8.0));

            let info = icon_button_sized(
                &mut row,
                "status.info",
                Icon::Info,
                state.ui.show_info,
                vec2(24.0, 24.0),
                false,
            );
            if info.hovered() {
                notwig_ui::widgets::tooltip(&mut row, &info, "Show or hide the info panel");
            }
            if info.pressed() {
                state.ui.show_info = !state.ui.show_info;
            }
            vertical_separator(&mut row, 24.0);
            let device_open = state.ui.currently_opened == Some(OpenedEditor::DeviceEditor);
            let device = icon_button_sized(
                &mut row,
                "status.device",
                Icon::Sliders,
                device_open,
                vec2(24.0, 24.0),
                false,
            );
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
            let clip = icon_button_sized(
                &mut row,
                "status.clip",
                Icon::Clip,
                clip_open,
                vec2(24.0, 24.0),
                false,
            );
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
        });
    }
}

/// Exact drawing for the windows pane.
pub(crate) struct WindowsDrawer;

impl WindowsDrawer {
    pub(crate) fn draw(ui: &mut UiBuilder) {
        core_ui_state::<CoreUiState<'_>, _>(|state| {
            recovery_window(ui, state);
            device_browser_window(ui, state);
            NotificationsDrawer::draw(ui);
            HelpDrawer::draw(ui);
            DspLoadDrawer::draw(ui);
            RenderDrawer::draw(ui);
            SettingsDrawer::draw(ui);
            ProjectPickerDrawer::draw(ui);
        });
    }
}

/// Draws the commandpalette pane.
pub(crate) struct CommandPaletteDrawer;

impl CommandPaletteDrawer {
    pub(crate) fn draw(ui: &mut UiBuilder) {
        core_ui_state::<CoreUiState<'_>, _>(|state| {
            state
                .ui
                .command_palette_builder(ui, state.ctx, state.doc, state.runtime);
        });
    }
}

/// Draws the notifications window.
pub(crate) struct ProjectPickerDrawer;

impl ProjectPickerDrawer {
    pub(crate) fn draw(ui: &mut UiBuilder) {
        core_ui_state::<CoreUiState<'_>, _>(|state| {
            let theme = Theme::default();
            let screen = state.ctx.screen_rect();
            let Some(picker) = &state.runtime.project_picker else {
                return;
            };
            if picker.epoch != state.ui.project_picker_epoch {
                state.ui.project_picker_epoch = picker.epoch;
                state
                    .ui
                    .project_picker_name
                    .clone_from(&picker.suggested_name);
                state.ui.project_picker_confirm_overwrite = false;
            }
            let title = match picker.action {
                crate::shell::runtime::ProjectPickerAction::Open => "Open Project",
                crate::shell::runtime::ProjectPickerAction::SaveAs => "Save As",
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
                                        == crate::shell::runtime::ProjectPickerAction::SaveAs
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
                                            crate::shell::runtime::ProjectPickerAction::Open => {
                                                state
                                                    .ui
                                                    .emit(UiIntent::OpenProjectNamed(name.clone()));
                                            }
                                            crate::shell::runtime::ProjectPickerAction::SaveAs => {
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
                    if picker.action == crate::shell::runtime::ProjectPickerAction::SaveAs {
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
        });
    }
}

/// Draws the notifications window.
pub(crate) struct SettingsDrawer;

impl SettingsDrawer {
    pub(crate) fn draw(ui: &mut UiBuilder) {
        core_ui_state::<CoreUiState<'_>, _>(|state| {
            let theme = Theme::default();
            let screen = state.ctx.screen_rect();
            draw_window_closable(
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
                        crate::settings::SettingsCategory::Shortcuts,
                        crate::settings::SettingsCategory::Extensions,
                        crate::settings::SettingsCategory::Audio,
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
                                crate::settings::SettingsCategory::Audio => {
                                    state
                                        .ui
                                        .audio_settings_page_builder(&mut content, state.runtime);
                                }
                                crate::settings::SettingsCategory::Shortcuts => {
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
                                            for spec in crate::shell::commands::COMMANDS {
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
                                        .button_with_id(
                                            "settings.shortcuts.reset",
                                            "Reset defaults",
                                        )
                                        .pressed()
                                    {
                                        reset = true;
                                    }
                                    content.add(actions);
                                    if reset {
                                        state.ui.set_shortcuts(crate::shell::Shortcuts::default());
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
                                crate::settings::SettingsCategory::Extensions => {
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
                                        state.ui.emit(
                                            crate::shell::intent::UiIntent::ImportExtensionZip,
                                        );
                                    }
                                    if top_actions
                                        .button_with_id("settings.extensions.reload", "Reload")
                                        .pressed()
                                    {
                                        state
                                            .ui
                                            .emit(crate::shell::intent::UiIntent::ReloadExtensions);
                                    }
                                    if top_actions
                                        .button_with_id(
                                            "settings.extensions.refresh",
                                            "Refresh index",
                                        )
                                        .pressed()
                                    {
                                        state.ui.emit(
                                            crate::shell::intent::UiIntent::RefreshExtensionIndex,
                                        );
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
                                        .button_with_id(
                                            "settings.extensions.index.add",
                                            "Add index",
                                        )
                                        .pressed()
                                    {
                                        add_index = true;
                                    }
                                    if index_actions
                                        .button_with_id(
                                            "settings.extensions.index.refresh",
                                            "Refresh",
                                        )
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
                                        state.ui.emit(
                                            crate::shell::intent::UiIntent::SetExtensionIndexes {
                                                indexes: next_indexes,
                                            },
                                        );
                                    } else if add_index {
                                        let url = state.ui.extension_index_input.trim().to_owned();
                                        if !url.is_empty() && !next_indexes.contains(&url) {
                                            next_indexes.push(url);
                                            state.ui.emit(
                                                crate::shell::intent::UiIntent::SetExtensionIndexes {
                                                    indexes: next_indexes,
                                                },
                                            );
                                            state.ui.extension_index_input.clear();
                                        }
                                    }
                                    if refresh_index {
                                        state.ui.emit(
                                            crate::shell::intent::UiIntent::RefreshExtensionIndex,
                                        );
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
                                                crate::shell::runtime::ExtensionStatusView::Discovered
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
                                        state.runtime.extensions.iter().filter(|extension| {
                                            match filter {
                                                1 => matches!(
                                                    extension.status,
                                                    crate::shell::runtime::ExtensionStatusView::Discovered
                                                ),
                                                2 => extension.installed_hash.is_some(),
                                                _ => true,
                                            }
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
                                                format!(
                                                    "Targets: {}",
                                                    extension.targets.join(", ")
                                                ),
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
                                                format!(
                                                    "settings.extensions.toggle.{}",
                                                    extension.id
                                                ),
                                                if extension.enabled {
                                                    "Disable"
                                                } else {
                                                    "Enable"
                                                },
                                            )
                                            .pressed()
                                        {
                                            state.ui.emit(
                                                crate::shell::intent::UiIntent::SetExtensionEnabled {
                                                    id: extension.id.clone(),
                                                    enabled: !extension.enabled,
                                                },
                                            );
                                        }
                                        if actions
                                            .button_with_id(
                                                format!(
                                                    "settings.extensions.reload.{}",
                                                    extension.id
                                                ),
                                                "Reload",
                                            )
                                            .pressed()
                                        {
                                            state
                                                .ui
                                                .emit(crate::shell::intent::UiIntent::ReloadExtensions);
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
                                                crate::shell::intent::UiIntent::UninstallExtension {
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
        });
    }
}

/// Draws the notifications window.
pub(crate) struct RenderDrawer;

impl RenderDrawer {
    pub(crate) fn draw(ui: &mut UiBuilder) {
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
                        let mut depth_row = ui.row(6.0, Padding::ZERO);
                        let _ = teilbar_ui::widgets::combo_box_sized(
                            &mut depth_row,
                            "render.depth",
                            &mut depth_index,
                            &mut depth_open,
                            &depth_labels,
                            140.0,
                        );
                        ui.add(depth_row);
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
                            crate::shell::widgets::format_beats(
                                state.ui.render_start,
                                bar_length,
                                beat_length
                            ),
                            crate::shell::widgets::format_beats(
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
        });
    }
}

/// Draws the notifications window.
pub(crate) struct DspLoadDrawer;

impl DspLoadDrawer {
    pub(crate) fn draw(ui: &mut UiBuilder) {
        core_ui_state::<CoreUiState<'_>, _>(|state| {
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
        });
    }
}

/// Draws the notifications window.
pub(crate) struct HelpDrawer;

impl HelpDrawer {
    pub(crate) fn draw(ui: &mut UiBuilder) {
        core_ui_state::<CoreUiState<'_>, _>(|state| {
            let theme = Theme::default();
            let screen = state.ctx.screen_rect();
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
                    notwig_ui::widgets::scroll_area(
                        ui,
                        "help.scroll",
                        &mut help_scroll,
                        470.0,
                        |ui| {
                            ui.label_with_style(
                        "Command shortcuts reflect your current bindings; customize them in \
                         Settings -> Shortcuts.",
                        UiTextStyle {
                            font: UiFont::proportional(12.0),
                            color: theme.text_muted,
                        },
                    );
                            for category in crate::shell::commands::CommandCategory::ALL {
                                ui.label_with_style(
                                    category.label(),
                                    UiTextStyle {
                                        font: UiFont::proportional(11.0),
                                        color: theme.text_muted,
                                    },
                                );
                                for spec in crate::shell::commands::COMMANDS
                                    .iter()
                                    .filter(|spec| spec.category == category)
                                {
                                    ui.label_with_style(
                                        format!(
                                            "{}  {} — {}",
                                            crate::help_drawer::binding_label(
                                                &state.ui.shortcuts,
                                                spec.command
                                            ),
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
                        },
                    );
                    state.ui.help_scroll = help_scroll;
                    if ui.button_with_id("help.close", "Close").pressed() {
                        state.ui.show_help = false;
                    }
                },
            );
        });
    }
}

/// Draws the notifications window.
pub(crate) struct NotificationsDrawer;

impl NotificationsDrawer {
    pub(crate) fn draw(ui: &mut UiBuilder) {
        core_ui_state::<CoreUiState<'_>, _>(|state| {
            let theme = Theme::default();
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
        });
    }
}
