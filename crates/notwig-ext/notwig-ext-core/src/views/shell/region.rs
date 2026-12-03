//! Builder-based shell region.

use egui::emath::{Pos2, Rect, vec2};
use notwig_ext_api::{ExtensionError, Task, UiBuilder};
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiColor, UiFont, UiFontFamily, UiTextStyle};

use crate::intent::UiIntent;
use crate::regions::ShellRegion;
use crate::state::OpenedEditor;
use crate::ui_state::CoreUiState;
use crate::{Icon, NotwigUi};

/// Guest-leaf key for the un-migrated application body.
pub const BODY_LEAF: &str = "notwig.core.body";

const APP_BAR_HEIGHT: f32 = 28.0;
const TOP_BAR_HEIGHT: f32 = 34.0;
const STATUS_BAR_HEIGHT: f32 = 40.0;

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
        top_bar(&mut ui, state, available.x);
        ui.guest_egui(
            BODY_LEAF,
            vec2(
                available.x,
                (available.y - APP_BAR_HEIGHT - TOP_BAR_HEIGHT - STATUS_BAR_HEIGHT).max(0.0),
            ),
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
