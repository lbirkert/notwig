//! UI and session state, split by the extension that owns it.

use std::collections::{BTreeMap, BTreeSet};

use egui::Rect;
use notwig_core::selection::ProjectSelection;
use notwig_core::{ProjectDoc, TrackId};
use notwig_ui::shell_widgets::SnapSettings;
use teilbar::prelude::*;

use crate::audio_editor::ClipEditorState;
use crate::clipboard::Clipboard;
use crate::device_editor::DeviceBrowserState;
use crate::midi_editor::MidiEditorState;
use crate::shell::commands::{ShortcutCommand, Shortcuts};
use crate::shell::drop_target::DragPreview;
use crate::shell::intent::UiIntent;
use crate::state::{
    AudioFilesView, AudioSettingsValue, AudioSettingsView, AutomationEditorState, DspAnalysisView,
    EditFocus, OpenedEditor, TransportView, Viewport,
};

/// Shell state: open windows/panels, intents, notifications, and layout flags.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct AppShellState {
    pub intents: Vec<UiIntent>,
    pub(crate) extension_bottom_panel: Option<String>,
    pub(crate) extension_panel_keyboard: bool,
    pub show_notifications: bool,
    pub show_help: bool,
    pub(crate) combo_states: BTreeMap<String, (usize, bool)>,
    pub show_info: bool,
    pub currently_opened: Option<OpenedEditor>,
    pub edit_focus: EditFocus,
    pub settings_open: bool,
    pub settings_category: crate::settings::SettingsCategory,
    pub dsp_open: bool,
    pub render_open: bool,
    pub editor_panel_height: f32,
    pub extension_panel_height: f32,
    pub sidebar_width: f32,
    pub last_pointer: Option<egui::Pos2>,
    pub platform_pointer: Option<egui::Pos2>,
    pub top_file_open: bool,
    pub top_file_recent_open: bool,
    pub engine_menu_open: bool,
    pub window_rects: BTreeMap<String, egui::Rect>,
    pub notifications: Vec<crate::state::Notification>,
    pub(crate) clock: f64,
}

impl Default for AppShellState {
    fn default() -> Self {
        Self {
            intents: Vec::new(),
            extension_bottom_panel: None,
            extension_panel_keyboard: false,
            show_notifications: false,
            show_help: false,
            combo_states: BTreeMap::new(),
            show_info: true,
            currently_opened: Some(OpenedEditor::DeviceEditor),
            edit_focus: EditFocus::Timeline,
            settings_open: false,
            settings_category: crate::settings::SettingsCategory::Audio,
            dsp_open: false,
            render_open: false,
            editor_panel_height: 0.0,
            extension_panel_height: 0.0,
            sidebar_width: 250.0,
            last_pointer: None,
            platform_pointer: None,
            top_file_open: false,
            top_file_recent_open: false,
            engine_menu_open: false,
            window_rects: BTreeMap::new(),
            notifications: Vec::new(),
            clock: 0.0,
        }
    }
}

impl AppShellState {
    pub(crate) fn emit(&mut self, intent: UiIntent) {
        if !self.intents.contains(&intent) {
            self.intents.push(intent);
        }
    }

    pub fn set_platform_pointer(&mut self, pointer: Option<egui::Pos2>) {
        self.platform_pointer = pointer;
    }

    /// Opens one extension bottom panel and closes the active editor panel.
    pub fn open_extension_bottom_panel(&mut self, panel_id: impl Into<String>) {
        self.currently_opened = None;
        self.extension_bottom_panel = Some(panel_id.into());
    }

    /// Closes the active extension bottom panel.
    pub fn close_extension_bottom_panel(&mut self) {
        self.extension_bottom_panel = None;
    }

    pub(crate) fn open_settings(&mut self) {
        self.settings_open = true;
        self.settings_category = crate::settings::SettingsCategory::Audio;
    }
}

/// Timeline state: selection, viewport, snapping, and arranger layout.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AppTimelineState {
    pub selection: crate::state::Selection,
    pub viewport: Viewport,
    pub snap: SnapSettings,
    pub peak_hold: BTreeMap<TrackId, f32>,
    pub track_rows: BTreeMap<TrackId, Rect>,
    pub last_track_rows: BTreeMap<TrackId, Rect>,
    pub collapsed_tracks: BTreeSet<TrackId>,
    pub timeline_width: f32,
    pub timeline_left: f32,
    pub arranger_header_width: f32,
    pub arranger_rect: Rect,
    pub loop_drag_start: Option<notwig_core::TimeMus>,
    pub drag_preview: Option<DragPreview>,
    pub automation_visible_tracks: BTreeSet<TrackId>,
}

impl Default for AppTimelineState {
    fn default() -> Self {
        Self {
            selection: crate::state::Selection::default(),
            viewport: Viewport::default(),
            snap: SnapSettings::default(),
            peak_hold: BTreeMap::new(),
            track_rows: BTreeMap::new(),
            last_track_rows: BTreeMap::new(),
            collapsed_tracks: BTreeSet::new(),
            timeline_width: 0.0,
            timeline_left: 0.0,
            arranger_header_width: 0.0,
            arranger_rect: Rect::ZERO,
            loop_drag_start: None,
            drag_preview: None,
            automation_visible_tracks: BTreeSet::new(),
        }
    }
}

impl AppTimelineState {
    pub fn record_peak(&mut self, track_id: TrackId, peak: f32) -> f32 {
        let held = self.peak_hold.entry(track_id).or_insert(0.0);
        *held = held.max(peak.max(0.0));
        *held
    }

    pub fn reset_peak(&mut self, track_id: TrackId) {
        self.peak_hold.remove(&track_id);
    }

    pub fn selected_track(&self, doc: &ProjectDoc) -> Option<TrackId> {
        self.selection
            .primary_track()
            .filter(|id| doc.tracks.contains_key(id))
            .or_else(|| {
                self.selection
                    .tracks
                    .iter()
                    .copied()
                    .find(|id| doc.tracks.contains_key(id))
            })
    }

    pub(crate) fn track_at(&self, y: f32) -> Option<TrackId> {
        self.last_track_rows
            .iter()
            .chain(self.track_rows.iter())
            .find(|(_, rect)| rect.contains(egui::pos2(rect.center().x, y)))
            .map(|(track, _)| *track)
    }

    pub(crate) fn zoom_to_fit(&mut self, doc: &ProjectDoc) {
        let end = doc
            .arranger
            .clips
            .values()
            .map(|clip| clip.range.end.as_f64())
            .fold(0.0, f64::max)
            .max(1.0);
        let width = (self.timeline_width - self.arranger_header_width).max(1.0);
        self.viewport.start = notwig_core::TimeMus::zero();
        self.viewport.pixels_per_beat = (width / end as f32).clamp(
            crate::state::Viewport::MIN_PPB,
            crate::state::Viewport::MAX_PPB,
        );
    }

    fn sanitize(&mut self, doc: &ProjectDoc) {
        self.selection
            .tracks
            .retain(|id| doc.tracks.contains_key(id));
        self.selection
            .clips
            .retain(|id| doc.arranger.clips.contains_key(id));
        self.selection
            .devices
            .retain(|id| doc.devices.contains_key(id));
    }

    fn selected_audio_clip(&self, doc: &ProjectDoc) -> Option<notwig_core::ClipId> {
        self.selected_clip_of_kind(doc, |payload| {
            matches!(payload, notwig_core::ClipPayload::Audio(_))
        })
    }

    fn selected_midi_clip(&self, doc: &ProjectDoc) -> Option<notwig_core::ClipId> {
        self.selected_clip_of_kind(doc, |payload| {
            matches!(payload, notwig_core::ClipPayload::Midi(_))
        })
    }

    fn selected_clip_of_kind(
        &self,
        doc: &ProjectDoc,
        matches_kind: impl Fn(&notwig_core::ClipPayload) -> bool,
    ) -> Option<notwig_core::ClipId> {
        self.selection
            .primary_clip()
            .filter(|clip_id| {
                doc.arranger
                    .clips
                    .get(clip_id)
                    .is_some_and(|clip| matches_kind(&clip.payload))
            })
            .or_else(|| {
                self.selection.clips.iter().copied().find(|clip_id| {
                    doc.arranger
                        .clips
                        .get(clip_id)
                        .is_some_and(|clip| matches_kind(&clip.payload))
                })
            })
    }

    pub fn open_editor_for_clip(
        &mut self,
        shell: &mut AppShellState,
        editors: &mut AppEditorState,
        doc: &ProjectDoc,
        clip_id: notwig_core::ClipId,
    ) {
        let Some(clip) = doc.arranger.clips.get(&clip_id) else {
            return;
        };
        let track_id = clip.track_id;
        let is_midi = matches!(clip.payload, notwig_core::ClipPayload::Midi(_));
        self.selection.select_clip(clip_id, track_id, false);
        if is_midi {
            editors.open_midi_editor(shell, clip_id);
        } else {
            editors.open_clip_editor(shell, clip_id);
        }
    }

    pub fn toggle_clip_editor(
        &mut self,
        shell: &mut AppShellState,
        editors: &mut AppEditorState,
        doc: &ProjectDoc,
    ) {
        if matches!(
            shell.currently_opened,
            Some(OpenedEditor::ClipEditor | OpenedEditor::MidiEditor)
        ) {
            editors.close_clip_editor(shell);
            return;
        }
        if let Some(clip_id) = self
            .selection
            .primary_clip()
            .filter(|clip_id| doc.arranger.clips.contains_key(clip_id))
        {
            self.open_editor_for_clip(shell, editors, doc, clip_id);
            return;
        }
        if let Some(clip_id) = self.selected_midi_clip(doc) {
            editors.open_midi_editor(shell, clip_id);
        } else if let Some(clip_id) = self.selected_audio_clip(doc) {
            editors.open_clip_editor(shell, clip_id);
        } else {
            shell.currently_opened = Some(OpenedEditor::ClipEditor);
            shell.edit_focus = EditFocus::ClipEditor;
            editors.clear();
        }
    }
}

/// Editor state owned by the clip, MIDI, automation, and device editors.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct AppEditorState {
    pub clip_editor: Option<ClipEditorState>,
    pub clip_editor_content_rect: Rect,
    pub midi_editor: Option<MidiEditorState>,
    pub midi_editor_content_rect: Rect,
    pub automation_editor: Option<AutomationEditorState>,
    pub(crate) device_drag: Option<DeviceDragState>,
    pub last_touched_param: BTreeMap<notwig_core::DeviceId, notwig_core::ParamId>,
    pub device_param_search: String,
    pub device_param_scroll: f32,
    pub device_browser: Option<DeviceBrowserState>,
    pub(crate) extension_audio_sub_editors: Vec<notwig_ext_core::AudioSubEditorDescriptor>,
}

impl Default for AppEditorState {
    fn default() -> Self {
        Self {
            clip_editor: None,
            clip_editor_content_rect: Rect::NOTHING,
            midi_editor: None,
            midi_editor_content_rect: Rect::NOTHING,
            automation_editor: None,
            device_drag: None,
            last_touched_param: BTreeMap::new(),
            device_param_search: String::new(),
            device_param_scroll: 0.0,
            device_browser: None,
            extension_audio_sub_editors: Vec::new(),
        }
    }
}

impl AppEditorState {
    pub fn clear(&mut self) {
        self.clip_editor = None;
        self.midi_editor = None;
        self.automation_editor = None;
    }

    pub fn open_clip_editor(&mut self, shell: &mut AppShellState, clip_id: notwig_core::ClipId) {
        shell.extension_bottom_panel = None;
        shell.currently_opened = Some(OpenedEditor::ClipEditor);
        shell.edit_focus = EditFocus::ClipEditor;
        self.clip_editor = Some(ClipEditorState::new(clip_id));
        self.midi_editor = None;
        self.automation_editor = None;
    }

    pub fn open_midi_editor(&mut self, shell: &mut AppShellState, clip_id: notwig_core::ClipId) {
        shell.extension_bottom_panel = None;
        shell.currently_opened = Some(OpenedEditor::MidiEditor);
        shell.edit_focus = EditFocus::MidiEditor;
        self.midi_editor = Some(MidiEditorState::new(clip_id));
        self.clip_editor = None;
        self.automation_editor = None;
    }

    pub fn open_automation_editor(
        &mut self,
        shell: &mut AppShellState,
        lane_id: notwig_core::AutomationLaneId,
        curve: notwig_core::Curve,
    ) {
        shell.extension_bottom_panel = None;
        shell.currently_opened = Some(OpenedEditor::AutomationEditor);
        shell.edit_focus = EditFocus::AutomationEditor;
        self.automation_editor = Some(AutomationEditorState::new(lane_id, curve));
        self.clip_editor = None;
        self.midi_editor = None;
    }

    pub fn close_clip_editor(&mut self, shell: &mut AppShellState) {
        if matches!(
            shell.currently_opened,
            Some(OpenedEditor::ClipEditor | OpenedEditor::MidiEditor)
        ) {
            shell.currently_opened = None;
        }
        self.clear();
        shell.edit_focus = EditFocus::Timeline;
    }

    pub fn close_midi_editor(&mut self, shell: &mut AppShellState) {
        self.close_clip_editor(shell);
    }

    pub fn open_device_editor(&mut self, shell: &mut AppShellState) {
        shell.extension_bottom_panel = None;
        shell.currently_opened = Some(OpenedEditor::DeviceEditor);
        self.clear();
        shell.edit_focus = EditFocus::Timeline;
    }

    pub fn close_editor(&mut self, shell: &mut AppShellState) {
        shell.extension_bottom_panel = None;
        shell.currently_opened = None;
        self.clear();
        shell.edit_focus = EditFocus::Timeline;
    }

    pub fn toggle_device_editor(&mut self, shell: &mut AppShellState) {
        if shell.currently_opened == Some(OpenedEditor::DeviceEditor) {
            self.close_editor(shell);
        } else {
            self.open_device_editor(shell);
        }
    }

    pub fn set_extension_audio_sub_editors(
        &mut self,
        editors: Vec<notwig_ext_core::AudioSubEditorDescriptor>,
    ) {
        self.extension_audio_sub_editors = editors;
        let still_present = self.clip_editor.as_ref().is_some_and(|state| {
            state
                .sub_editor
                .extension_id()
                .is_none_or(|id| self.extension_audio_sub_editors.iter().any(|e| e.id == id))
        });
        if !still_present && let Some(state) = &mut self.clip_editor {
            state.switch_sub_editor(crate::audio_editor::AudioSubEditor::AudioEvents);
        }
    }

    pub fn sanitize(
        &mut self,
        shell: &AppShellState,
        timeline: &AppTimelineState,
        doc: &ProjectDoc,
    ) {
        match shell.currently_opened {
            Some(OpenedEditor::ClipEditor) => {
                let selected = timeline.selected_audio_clip(doc);
                match (
                    selected,
                    self.clip_editor.as_ref().map(|state| state.clip_id),
                ) {
                    (Some(id), Some(current)) if current == id => {}
                    (Some(id), _) => self.clip_editor = Some(ClipEditorState::new(id)),
                    (None, _) => self.clip_editor = None,
                }
            }
            Some(OpenedEditor::MidiEditor) => {
                let selected = timeline.selected_midi_clip(doc);
                match (
                    selected,
                    self.midi_editor.as_ref().map(|state| state.clip_id),
                ) {
                    (Some(id), Some(current)) if current == id => {}
                    (Some(id), _) => self.midi_editor = Some(MidiEditorState::new(id)),
                    (None, _) => self.midi_editor = None,
                }
            }
            _ => {}
        }
    }
}

/// Command state: shortcut bindings, extension commands, and the command palette.
#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AppCommandState {
    pub(crate) shortcuts: Shortcuts,
    pub(crate) commands: Vec<notwig_ext_core::CommandDescriptor>,
    pub(crate) command_palette: Option<crate::command_palette_drawer::CommandPaletteState>,
    pub(crate) pending_builtin_command: Option<ShortcutCommand>,
    pub(crate) shortcut_editor: crate::shell::commands::ShortcutEditorState,
}

impl AppCommandState {
    #[must_use]
    pub fn command_palette_open(&self) -> bool {
        self.command_palette.is_some()
    }

    pub(crate) fn open_command_palette(&mut self) {
        self.command_palette = Some(crate::command_palette_drawer::CommandPaletteState::default());
    }

    pub(crate) fn capture_shortcut(&mut self, input: &UiInput) {
        let Some(command_id) = self.shortcut_editor.capture.clone() else {
            return;
        };
        let captured = if input.key_escape {
            Some(None)
        } else {
            input.pressed_keys.first().map(|key| {
                Some(crate::shell::commands::KeyChord::from_modifiers(
                    *key,
                    egui::Modifiers {
                        alt: input.alt,
                        ctrl: input.ctrl,
                        shift: input.shift,
                        mac_cmd: false,
                        command: input.command,
                    },
                ))
            })
        };
        match captured {
            Some(Some(chord)) => {
                self.shortcuts.assign_id(&command_id, chord);
                self.shortcut_editor.capture = None;
            }
            Some(None) => self.shortcut_editor.capture = None,
            None => {}
        }
    }

    #[must_use]
    pub fn shortcuts(&self) -> &Shortcuts {
        &self.shortcuts
    }

    pub fn set_shortcuts(&mut self, shortcuts: Shortcuts) {
        self.shortcuts = shortcuts;
        let extension_commands = self.commands.clone();
        self.shortcuts.add_defaults(&extension_commands);
    }

    pub fn set_extension_commands(&mut self, commands: Vec<notwig_ext_core::CommandDescriptor>) {
        self.commands.clone_from(&commands);
        self.shortcuts.add_defaults(&commands);
    }

    #[must_use]
    pub fn commands(&self) -> &[notwig_ext_core::CommandDescriptor] {
        &self.commands
    }

    #[must_use]
    pub fn take_shortcuts_dirty(&mut self) -> bool {
        self.shortcuts.take_dirty()
    }
}

/// Settings window state.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AppSettingsState {
    pub(crate) audio_draft: AudioSettingsValue,
    pub(crate) extension_index_input: String,
    pub(crate) extension_filter: u8,
}

/// Render window state.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct AppRenderState {
    pub render_start: notwig_core::TimeMus,
    pub render_end: notwig_core::TimeMus,
    pub render_options: crate::shell::intent::ExportOptions,
    pub render_progress: Option<f32>,
}

impl Default for AppRenderState {
    fn default() -> Self {
        Self {
            render_start: notwig_core::TimeMus::zero(),
            render_end: notwig_core::TimeMus::zero(),
            render_options: crate::shell::intent::ExportOptions::default(),
            render_progress: None,
        }
    }
}

impl AppRenderState {
    pub fn open(&mut self, doc: &ProjectDoc) {
        self.render_start = notwig_core::TimeMus::zero();
        self.render_end = doc
            .arranger
            .clips
            .values()
            .map(|clip| clip.range.end)
            .max()
            .unwrap_or_else(|| notwig_core::TimeMus::new(4, 1));
    }
}

/// Project picker window state.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AppProjectPickerState {
    pub(crate) epoch: u64,
    pub(crate) name: String,
    pub(crate) confirm_overwrite: bool,
}

/// Spectrum analyzer state owned by the sidebar.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AppAnalyzerState {
    pub open: bool,
    pub pre: bool,
    pub post: bool,
    pub resolution: usize,
    pub speed: usize,
    pub tilt: f32,
    pub range: (f32, f32),
}

impl Default for AppAnalyzerState {
    fn default() -> Self {
        Self {
            open: false,
            pre: true,
            post: false,
            resolution: 1,
            speed: 1,
            tilt: 4.5,
            range: (-100.0, 0.0),
        }
    }
}

/// F1 debug viewer state.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AppDebugState {
    pub scroll: egui::Vec2,
    pub viewer_open: bool,
    pub fps: f32,
    pub frame_time_ms: f32,
    pub frame_jitter_ms: f32,
    #[serde(skip)]
    pub last_frame_instant: Option<std::time::Instant>,
    #[serde(skip)]
    pub last_frame_dt: Option<f64>,
}

impl Default for AppDebugState {
    fn default() -> Self {
        Self {
            scroll: egui::Vec2::ZERO,
            viewer_open: false,
            fps: 0.0,
            frame_time_ms: 0.0,
            frame_jitter_ms: 0.0,
            last_frame_instant: None,
            last_frame_dt: None,
        }
    }
}

/// Host-side composition of the UI slices. Extensions never fetch this; they
/// fetch the `App*Ep` matching only the slice they own.
#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AppUiState {
    pub shell: AppShellState,
    pub timeline: AppTimelineState,
    pub editors: AppEditorState,
    pub commands: AppCommandState,
    pub settings: AppSettingsState,
    pub render: AppRenderState,
    pub project_picker: AppProjectPickerState,
    pub analyzer: AppAnalyzerState,
    pub debug: AppDebugState,
}

impl std::ops::Deref for AppUiState {
    type Target = AppTimelineState;

    fn deref(&self) -> &Self::Target {
        &self.timeline
    }
}

impl std::ops::DerefMut for AppUiState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.timeline
    }
}

impl AppUiState {
    pub(crate) fn emit(&mut self, intent: UiIntent) {
        self.shell.emit(intent);
    }

    pub(crate) fn open_editor_for_clip(&mut self, doc: &ProjectDoc, clip_id: notwig_core::ClipId) {
        self.timeline
            .open_editor_for_clip(&mut self.shell, &mut self.editors, doc, clip_id);
    }

    pub(crate) fn open_automation_editor(
        &mut self,
        lane_id: notwig_core::AutomationLaneId,
        curve: notwig_core::Curve,
    ) {
        self.editors
            .open_automation_editor(&mut self.shell, lane_id, curve);
    }

    pub fn apply_selection(&mut self, selection: &ProjectSelection) {
        crate::selection::apply_selection(&mut self.timeline, &mut self.editors, selection);
    }

    pub fn project_selection(&self, doc: &ProjectDoc) -> ProjectSelection {
        crate::selection::project_selection(&self.timeline, &self.editors, doc)
    }

    pub fn set_shortcuts(&mut self, shortcuts: Shortcuts) {
        self.commands.set_shortcuts(shortcuts);
    }

    pub fn set_extension_commands(&mut self, commands: Vec<notwig_ext_core::CommandDescriptor>) {
        self.commands.set_extension_commands(commands);
    }

    pub fn set_extension_audio_sub_editors(
        &mut self,
        editors: Vec<notwig_ext_core::AudioSubEditorDescriptor>,
    ) {
        self.editors.set_extension_audio_sub_editors(editors);
    }

    pub fn take_shortcuts_dirty(&mut self) -> bool {
        self.commands.take_shortcuts_dirty()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn prepare_frame(
        &mut self,
        ui: &mut UiBuilder,
        doc: &ProjectDoc,
        files: &AudioFilesView,
        clipboard: &Clipboard,
        transport: &TransportView,
        dsp: &DspAnalysisView,
        audio_settings: &AudioSettingsView,
    ) {
        prepare_frame(
            ui,
            self,
            doc,
            files,
            clipboard,
            transport,
            dsp,
            audio_settings,
        );
    }
}

pub(crate) fn prepare_frame(
    ui: &mut UiBuilder,
    state: &mut AppUiState,
    doc: &ProjectDoc,
    files: &AudioFilesView,
    clipboard: &Clipboard,
    transport: &TransportView,
    dsp: &DspAnalysisView,
    audio_settings: &AudioSettingsView,
) {
    let input = ui.input().clone();
    let clipboard = prepare_inner(
        &mut state.shell,
        &mut state.timeline,
        &mut state.editors,
        &mut state.commands,
        &mut state.settings,
        &mut state.render,
        &mut state.debug,
        &input,
        doc,
        files,
        clipboard,
        transport,
        dsp,
        audio_settings,
    );
    if let Some(text) = clipboard {
        ui.copy_to_clipboard(text);
    }
}

#[allow(clippy::too_many_arguments)]
fn prepare_inner(
    shell: &mut AppShellState,
    timeline: &mut AppTimelineState,
    editors: &mut AppEditorState,
    commands: &mut AppCommandState,
    settings: &mut AppSettingsState,
    render: &mut AppRenderState,
    debug: &mut AppDebugState,
    input: &UiInput,
    doc: &ProjectDoc,
    files: &AudioFilesView,
    clipboard: &Clipboard,
    transport: &TransportView,
    dsp: &DspAnalysisView,
    audio_settings: &AudioSettingsView,
) -> Option<String> {
    shell.intents.clear();
    if input.pressed_keys.contains(&egui::Key::F1) {
        debug.viewer_open = !debug.viewer_open;
    }
    let now = std::time::Instant::now();
    if let Some(previous) = debug.last_frame_instant {
        let dt = now.duration_since(previous).as_secs_f64();
        if dt > 0.0 && dt < 1.0 {
            debug.fps = 1.0 / dt as f32;
            debug.frame_time_ms = (dt * 1000.0) as f32;
            if let Some(previous_dt) = debug.last_frame_dt {
                debug.frame_jitter_ms = ((dt - previous_dt).abs() * 1000.0) as f32;
            }
            debug.last_frame_dt = Some(dt);
        }
    }
    debug.last_frame_instant = Some(now);
    sanitize(timeline, editors, shell, doc);
    timeline.last_track_rows = std::mem::take(&mut timeline.track_rows);
    crate::drag_drop::handle_dropped_files(shell, timeline, editors, input, doc, files);
    crate::drag_drop::update_drag_preview(shell, timeline, editors, input, doc, files);
    timeline.track_rows.clear();
    let clipboard = if let Some(command) = commands.pending_builtin_command.take() {
        crate::shortcuts::handle_shortcuts_inner(
            commands,
            shell,
            timeline,
            editors,
            settings,
            render,
            audio_settings,
            input,
            doc,
            clipboard,
            transport,
            dsp,
            Some(command),
        )
    } else {
        crate::shortcuts::handle_shortcuts_inner(
            commands,
            shell,
            timeline,
            editors,
            settings,
            render,
            audio_settings,
            input,
            doc,
            clipboard,
            transport,
            dsp,
            None,
        )
    };
    shell.extension_panel_keyboard = false;
    clipboard
}

fn sanitize(
    timeline: &mut AppTimelineState,
    editors: &mut AppEditorState,
    shell: &AppShellState,
    doc: &ProjectDoc,
) {
    timeline.sanitize(doc);
    editors.sanitize(shell, timeline, doc);
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub(crate) struct DeviceDragState {
    pub(crate) device_id: notwig_core::DeviceId,
    pub(crate) chain_id: notwig_core::DeviceChainId,
    pub(crate) origin: usize,
    pub(crate) target: usize,
    pub(crate) cards: Vec<(notwig_core::DeviceId, Rect)>,
}
