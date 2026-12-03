use egui::{Color32, CornerRadius, Id, Rect, Sense, Vec2};
use notwig_core::sequencer::{AudioClipData, AudioSlice};
use notwig_core::{
    AudioSubEditorClip, AudioSubEditorContext, AudioSubEditorDescriptor, AudioWaveformColumn,
    AudioWaveformPreview, CommandEffect,
};
use notwig_core::{ClipPayload, ProjectDoc, TimeMus};

use crate::intent::UiIntent;
use crate::runtime::RuntimeView;
use crate::shell::NotwigUi;
use crate::state::Viewport;
use crate::theme;
use crate::timeline::{ClipChrome, ClipChromeDrag, ClipChromeEdge, TimelineGrid};
use crate::views::device_editor::panel_render::{paint_panel_frame_keyed, panel_input};
use crate::views::device_editor::theme_snapshot;
use crate::waveform::WaveformGain;

mod range_selection;
mod slice_gestures;
mod slice_paint;

use range_selection::{draw_selection, handle_background, handle_bar_drag, preview_bar_drag};
use slice_gestures::handle_slice;
use slice_paint::draw_slice;

use super::SCROLLBAR_H;
use super::actions::handle_clip_editor_actions;
use super::geometry::{group_move_shift, group_starts, slice_geometry};
use super::model::{editor_slices, source_duration};
use super::navigation::{clip_editor_navigation, clip_editor_scrollbar};
use super::state::{AudioSubEditor, ClipEdge, ClipEdgeDrag};

const CLIP_HEADER_W: f32 = 120.0;
const RULER_H: f32 = 38.0;

pub(super) fn playhead_for_strip(runtime: &RuntimeView) -> TimeMus {
    crate::timeline::playhead_for_strip(runtime)
}

pub(super) fn event_color(doc: &ProjectDoc, clip: &notwig_core::ClipEntity) -> Color32 {
    crate::timeline::clip_color(doc, clip)
}

impl NotwigUi {
    pub(crate) fn clip_editor_panel(
        &mut self,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) {
        let Some(mut state) = self.clip_editor.clone() else {
            self.clip_editor_placeholder(ctx);
            return;
        };
        let Some(clip) = doc.arranger.clips.get(&state.clip_id).cloned() else {
            self.close_clip_editor();
            return;
        };
        let ClipPayload::Audio(audio) = &clip.payload else {
            self.close_clip_editor();
            return;
        };
        let mut audio = audio.clone();
        let map = doc.tempo_map();
        if !state.initialized {
            state.viewport.start = (clip.range.start - TimeMus::new(4, 1)).max(TimeMus::zero());
            state.initialized = true;
        }
        let clip_start = clip.range.start;
        let display_range = state.preview_range.unwrap_or(clip.range);
        let mut snap = self.state.snap;
        let extension_editors = self.extension_audio_sub_editors.clone();

        handle_clip_editor_actions(
            self,
            ctx,
            &mut state,
            &mut audio,
            &clip,
            &map,
            &runtime.clipboard,
            runtime.playhead,
        );

        let open = crate::views::panel::bottom_panel_styled(
            ctx,
            crate::views::panel::PanelConfig {
                id: "clip_editor_panel",
                resizable: true,
                default_height: 420.0,
                min_height: 120.0,
                max_height: 700.0,
                collapse_height: 180.0,
                handle_id: "clip-editor-panel",
                handle_tooltip: "Drag down to close",
            },
            theme::PANEL,
            egui::Margin::same(0),
            |ui| {
                let width = ui.available_width().max(320.0);
                let height = (ui.available_height() - SCROLLBAR_H).max(120.0);
                let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
                let header = Rect::from_min_max(
                    rect.min,
                    egui::pos2(rect.left() + CLIP_HEADER_W, rect.bottom()),
                );
                let content = Rect::from_min_max(egui::pos2(header.right(), rect.top()), rect.max);
                let ruler = Rect::from_min_size(content.min, Vec2::new(content.width(), RULER_H));
                let lanes =
                    Rect::from_min_max(egui::pos2(content.left(), ruler.bottom()), content.max);
                self.clip_editor_content_rect = content;
                if ui.rect_contains_pointer(rect) && ui.input(|input| input.pointer.any_pressed()) {
                    self.edit_focus = crate::state::EditFocus::ClipEditor;
                }

                clip_editor_navigation(&mut state, ui, content);

                let ppb = state
                    .viewport
                    .pixels_per_beat
                    .clamp(Viewport::MIN_PPB, Viewport::MAX_PPB);
                let bar_length = doc.meta.bar_length();
                let beat_length = doc.meta.beat_length();
                let grid = snap.step(ppb, bar_length);
                let timeline_grid =
                    TimelineGrid::new(state.viewport.start, ppb, bar_length, beat_length, snap);
                let clip_start_x = timeline_grid.x_for_beat(display_range.start, content.left());
                let clip_end_x = timeline_grid.x_for_beat(display_range.end, content.left());

                let painter = ui.painter().clone();
                painter.rect_filled(rect, CornerRadius::ZERO, theme::PANEL);
                painter.rect_filled(header, CornerRadius::ZERO, theme::PANEL_LIGHT);
                painter.rect_filled(lanes, CornerRadius::ZERO, theme::LANE);

                let strip_rect =
                    Rect::from_min_max(rect.min, egui::pos2(content.right(), rect.top() + RULER_H));
                let strip = crate::timeline::BeatStrip {
                    grid: timeline_grid,
                    header_width: CLIP_HEADER_W,
                    header_label: None,
                    loop_range: if doc.transport.loop_enabled {
                        doc.transport.loop_range
                    } else {
                        None
                    },
                    time_selection: state.bar_selection,
                    play_start: runtime.play_start,
                    playhead: playhead_for_strip(runtime),
                    show_play_start: true,
                    loop_bottom_inset: 14.0,
                };
                if let Some(action) = strip.show(
                    ui,
                    strip_rect,
                    Id::new(("clip-editor-ruler", state.clip_id)),
                ) {
                    match action {
                        crate::timeline::BeatStripAction::Locate(beat) => {
                            self.emit(UiIntent::SetPlayStart(beat));
                        }
                        crate::timeline::BeatStripAction::SetLoop(range) => {
                            self.emit(UiIntent::SetLoopRange(range));
                        }
                    }
                }
                let header_rect = Rect::from_min_max(
                    rect.min,
                    egui::pos2(rect.left() + CLIP_HEADER_W, rect.top() + RULER_H),
                );
                ui.scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(header_rect)
                        .layout(egui::Layout::left_to_right(egui::Align::Center)),
                    |ui| {
                        ui.add_space(8.0);
                        let active_label = state.sub_editor.extension_id().map_or_else(
                            || state.sub_editor.label().to_owned(),
                            |id| {
                                extension_editors
                                    .iter()
                                    .find(|editor| editor.id == id)
                                    .map_or_else(
                                        || "Extension".into(),
                                        |editor| editor.title.clone(),
                                    )
                            },
                        );
                        ui.menu_button(active_label, |ui| {
                            for editor in AudioSubEditor::ALL {
                                if ui
                                    .selectable_label(state.sub_editor == editor, editor.label())
                                    .clicked()
                                {
                                    state.switch_sub_editor(editor);
                                    ui.close();
                                }
                            }
                            if !extension_editors.is_empty() {
                                ui.separator();
                                for editor in &extension_editors {
                                    let selected =
                                        state.sub_editor.extension_id() == Some(editor.id.as_str());
                                    if ui.selectable_label(selected, &editor.title).clicked() {
                                        state.switch_sub_editor(AudioSubEditor::Extension(
                                            editor.id.clone(),
                                        ));
                                        ui.close();
                                    }
                                }
                            }
                        })
                        .response
                        .on_hover_text("Audio editor surface");
                    },
                );
                let clipped = painter.with_clip_rect(content);
                let bypass = snap.bypassed(ui.input(|input| input.modifiers));
                let slices = editor_slices(&clip, &audio);
                let slice_top = lanes.top() + 8.0;
                let slice_bottom = lanes.bottom() - 8.0;

                if clip_start_x > lanes.left() {
                    clipped.rect_filled(
                        Rect::from_min_max(lanes.min, egui::pos2(clip_start_x, lanes.bottom())),
                        CornerRadius::ZERO,
                        Color32::from_black_alpha(110),
                    );
                }
                if clip_end_x < lanes.right() {
                    clipped.rect_filled(
                        Rect::from_min_max(egui::pos2(clip_end_x, lanes.top()), lanes.max),
                        CornerRadius::ZERO,
                        Color32::from_black_alpha(110),
                    );
                }
                timeline_grid.draw(&clipped, lanes);

                if state.sub_editor == AudioSubEditor::AudioEvents {
                    let bg_resp = ui.interact(
                        lanes,
                        Id::new(("clip-editor-bg", state.clip_id)),
                        Sense::click_and_drag(),
                    );
                    handle_background(
                        ui,
                        &mut state,
                        &bg_resp,
                        timeline_grid,
                        content.left(),
                        snap,
                    );

                    let drag_pointer = ui
                        .input(|input| input.pointer.hover_pos())
                        .or_else(|| state.drag.map(|drag| drag.origin_pointer));
                    let drag_delta = state.drag.map_or(0.0, |drag| {
                        drag_pointer.map_or(0.0, |pointer| {
                            f64::from(pointer.x - drag.origin_pointer.x) / f64::from(ppb)
                        })
                    });
                    let starts = group_starts(&slices, &state.selected, state.drag);
                    let node_shift = state.drag.map_or(TimeMus::zero(), |drag| {
                        group_move_shift(
                            drag,
                            drag_delta,
                            clip_start,
                            grid,
                            bypass,
                            TimeMus::zero() - display_range.start,
                            &starts,
                        )
                    });
                    let bar_preview_shift = preview_bar_drag(&mut state, ui, grid, bypass, ppb);

                    handle_bar_drag(
                        self,
                        ui,
                        &mut state,
                        &mut audio,
                        &clip,
                        &map,
                        &slices,
                        timeline_grid,
                        content.left(),
                        lanes,
                        ppb,
                        grid,
                        bypass,
                    );

                    for slice in &slices {
                        let geometry = slice_geometry(
                            slice,
                            state.drag,
                            drag_delta,
                            node_shift,
                            &map,
                            clip_start,
                            grid,
                            bypass,
                            TimeMus::zero() - display_range.start,
                            state.selected.contains(&slice.id),
                        );
                        let start = if state
                            .bar_drag
                            .as_ref()
                            .is_some_and(|drag| drag.slices.contains(&slice.id))
                        {
                            slice.start + bar_preview_shift
                        } else {
                            geometry.start
                        };
                        let selected = state.selected.contains(&slice.id);
                        let paint = draw_slice(
                            &painter,
                            doc,
                            runtime,
                            &clip,
                            &audio,
                            slice,
                            &geometry,
                            start,
                            timeline_grid,
                            content.left(),
                            clip_start,
                            &map,
                            slice_top,
                            slice_bottom,
                            lanes,
                            selected,
                        );
                        handle_slice(
                            self,
                            ui,
                            &painter,
                            &mut state,
                            &mut audio,
                            &slices,
                            &map,
                            &clip,
                            slice,
                            &paint,
                            ppb,
                            grid,
                            snap,
                            timeline_grid,
                            content.left(),
                            bypass,
                        );
                    }
                } else if state.sub_editor == AudioSubEditor::Gain {
                    super::curve::draw_curve_sub_editor(
                        self,
                        ui,
                        &mut state,
                        &mut audio,
                        &clip,
                        runtime,
                        map,
                        timeline_grid,
                        lanes,
                        notwig_core::CurveTarget::Gain,
                        super::curve::gain_style(),
                    );
                } else if let Some(editor) = state
                    .sub_editor
                    .extension_id()
                    .and_then(|id| extension_editors.iter().find(|editor| editor.id == id))
                {
                    self.extension_audio_sub_editor(
                        ui,
                        &state,
                        &clip,
                        &audio,
                        doc,
                        runtime,
                        snap,
                        grid,
                        timeline_grid,
                        lanes,
                        editor,
                        &slices,
                    );
                }

                if let Some(preview) = &self.drag_preview
                    && matches!(
                        preview.target,
                        crate::intent::DropAudioTarget::ClipEditor { clip_id }
                            if clip_id == state.clip_id
                    )
                {
                    let x1 = timeline_grid.x_for_beat(clip_start + preview.at, content.left());
                    let x2 = timeline_grid
                        .x_for_beat(clip_start + preview.at + preview.duration, content.left());
                    let rect = Rect::from_min_max(
                        egui::pos2(x1, slice_top),
                        egui::pos2(x2.max(x1 + 2.0), slice_bottom),
                    )
                    .intersect(lanes);
                    crate::timeline::draw_drop_preview(
                        &painter,
                        rect,
                        &preview.path,
                        preview.analyzing,
                    );
                }

                let mut chrome_drag = state.edge_drag.map(|drag| ClipChromeDrag {
                    edge: match drag.edge {
                        ClipEdge::Start => ClipChromeEdge::Start,
                        ClipEdge::End => ClipChromeEdge::End,
                    },
                    start_pointer: drag.start_pointer,
                    origin: drag.origin,
                });
                let was_dragging = chrome_drag.is_some();
                let chrome = crate::timeline::draw_clip_chrome(
                    ui,
                    &clipped,
                    ClipChrome {
                        grid: timeline_grid,
                        content,
                        ruler,
                        lanes,
                        range: display_range,
                        origin: clip.range,
                        id_salt: Id::new(("clip-editor-clip-edge", state.clip_id)),
                        ppb,
                        snap_step: grid,
                        bypass,
                        start_label: "",
                        end_label: "",
                        start_color: crate::timeline::clip_color(doc, &clip),
                        end_color: crate::timeline::clip_color(doc, &clip),
                    },
                    &mut chrome_drag,
                );
                state.edge_drag = chrome_drag.map(|drag| ClipEdgeDrag {
                    edge: match drag.edge {
                        ClipChromeEdge::Start => ClipEdge::Start,
                        ClipChromeEdge::End => ClipEdge::End,
                    },
                    start_pointer: drag.start_pointer,
                    origin: drag.origin,
                });
                if let Some(range) = chrome.preview {
                    state.preview_range = Some(range);
                }
                if was_dragging && state.edge_drag.is_none() {
                    state.preview_range = None;
                }
                if let Some(range) = chrome.committed {
                    self.emit(UiIntent::SetClipRange {
                        clip_id: state.clip_id,
                        range,
                    });
                }

                draw_selection(
                    &clipped,
                    &state,
                    timeline_grid,
                    content.left(),
                    lanes,
                    ruler,
                    content,
                );
                if runtime.playing {
                    crate::timeline::draw_playhead(
                        &clipped,
                        lanes,
                        content.left(),
                        timeline_grid,
                        runtime.playhead,
                    );
                }

                let event_end = slices
                    .iter()
                    .map(|slice| clip.range.start + slice.start + source_duration(&map, slice))
                    .max()
                    .unwrap_or(clip.range.end);
                let content_end = event_end.max(clip.range.end) + TimeMus::new(4, 1);
                clip_editor_scrollbar(
                    ui,
                    &mut state,
                    &mut snap,
                    rect,
                    content,
                    content_end,
                    ppb,
                    bar_length,
                );
                self.state.snap = snap;
                true
            },
        );

        if open {
            self.clip_editor = Some(state);
        } else {
            self.close_clip_editor();
        }
    }
}

impl NotwigUi {
    #[allow(clippy::too_many_arguments)]
    fn extension_audio_sub_editor(
        &mut self,
        ui: &mut egui::Ui,
        state: &super::state::ClipEditorState,
        clip: &notwig_core::ClipEntity,
        audio: &AudioClipData,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
        snap: crate::widgets::SnapSettings,
        grid: TimeMus,
        timeline_grid: TimelineGrid,
        lanes: Rect,
        editor: &AudioSubEditorDescriptor,
        slices: &[AudioSlice],
    ) {
        let response = ui.interact(
            lanes,
            Id::new(("audio-sub-editor", state.clip_id, editor.id.as_str())),
            Sense::click_and_drag(),
        );
        if response.clicked() {
            response.request_focus();
        }
        let focused = response.has_focus();
        let input = panel_input(ui, lanes, lanes.size(), focused);
        let actions = if focused
            && self.edit_focus == crate::state::EditFocus::ClipEditor
            && self.shortcut_editor.capture.is_none()
        {
            let ctx = ui.ctx();
            let (copy, cut, paste) = self.shortcuts.copy_cut_paste_pressed(ctx);
            notwig_core::AudioSubEditorSelectionActions {
                copy,
                cut,
                paste,
                duplicate: self
                    .shortcuts
                    .was_pressed(ctx, crate::commands::ShortcutCommand::Duplicate),
                delete: self
                    .shortcuts
                    .was_pressed(ctx, crate::commands::ShortcutCommand::Delete),
                select_all: self
                    .shortcuts
                    .was_pressed(ctx, crate::commands::ShortcutCommand::SelectAll),
                paste_at: state
                    .bar_selection
                    .map_or(runtime.playhead, |range| range.start)
                    - clip.range.start,
            }
        } else {
            notwig_core::AudioSubEditorSelectionActions::default()
        };
        let clipboard = match &runtime.clipboard {
            crate::Clipboard::Curve(points) => points.clone(),
            _ => Vec::new(),
        };
        let context = AudioSubEditorContext {
            editor_id: editor.id.clone(),
            revision: doc.revision,
            clip_id: state.clip_id,
            track_id: clip.track_id,
            clip_range: clip.range,
            clip: AudioSubEditorClip::from(audio),
            selected_slices: slices
                .iter()
                .filter(|slice| state.selected.contains(&slice.id))
                .cloned()
                .collect(),
            time_selection: state
                .bar_selection
                .and_then(|range| super::geometry::local_range(clip, range)),
            playhead: runtime.playhead,
            loop_range: if doc.transport.loop_enabled {
                doc.transport.loop_range
            } else {
                None
            },
            tempo_bpm: doc.meta.tempo_bpm,
            sample_rate: doc.meta.sample_rate.value(),
            snap_enabled: snap.enabled,
            grid,
            bar_length: doc.meta.bar_length(),
            beat_length: doc.meta.beat_length(),
            viewport_start: state.viewport.start,
            pixels_per_beat: state.viewport.pixels_per_beat,
            width: lanes.width(),
            height: lanes.height(),
            waveform: waveform_preview(
                audio,
                clip,
                runtime,
                &doc.tempo_map(),
                timeline_grid,
                lanes,
            ),
            actions,
            clipboard,
            theme: theme_snapshot(),
            input,
        };
        let key = format!("audio-sub-editor:{}:{}", state.clip_id, editor.id);
        let frame = self
            .audio_sub_editor_host
            .as_mut()
            .and_then(|host| host.draw_audio_sub_editor(&editor.id, &context));
        let Some(frame) = frame else {
            paint_audio_sub_editor_placeholder(ui, lanes);
            return;
        };
        paint_panel_frame_keyed(self, ui, &key, &frame.panel, lanes);
        if focused {
            self.extension_panel_keyboard = true;
        }
        if let Some(points) = frame.clipboard {
            ui.ctx().copy_text("notwig-clipboard".into());
            self.emit(UiIntent::SetClipboard(crate::Clipboard::Curve(points)));
        }
        if !matches!(frame.effect, CommandEffect::None) {
            self.emit(UiIntent::ApplyExtensionEffect {
                revision: context.revision,
                effect: frame.effect,
            });
        }
    }

    /// Paints an extension audio sub-editor inside a builder guest-leaf rectangle.
    pub(crate) fn audio_sub_editor_leaf(
        &mut self,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
        clip_id: notwig_core::ClipId,
        editor_id: &str,
        rect: Rect,
    ) {
        let Some(state) = self.clip_editor.clone() else {
            return;
        };
        let Some(clip) = doc.arranger.clips.get(&clip_id).cloned() else {
            return;
        };
        let notwig_core::ClipPayload::Audio(audio) = &clip.payload else {
            return;
        };
        let Some(editor) = self
            .extension_audio_sub_editors
            .iter()
            .find(|editor| editor.id == editor_id)
            .cloned()
        else {
            return;
        };
        let mut ui = egui::Ui::new(
            ctx.clone(),
            egui::Id::new(("audio-sub-editor-leaf", clip_id, editor_id)),
            egui::UiBuilder::new().max_rect(rect),
        );
        let snap = self.state.snap;
        let ppb = state
            .viewport
            .pixels_per_beat
            .clamp(Viewport::MIN_PPB, Viewport::MAX_PPB);
        let bar_length = doc.meta.bar_length();
        let beat_length = doc.meta.beat_length();
        let grid = snap.step(ppb, bar_length);
        let timeline_grid =
            TimelineGrid::new(state.viewport.start, ppb, bar_length, beat_length, snap);
        let slices = editor_slices(&clip, audio);
        self.extension_audio_sub_editor(
            &mut ui,
            &state,
            &clip,
            audio,
            doc,
            runtime,
            snap,
            grid,
            timeline_grid,
            rect,
            &editor,
            &slices,
        );
    }

    fn clip_editor_placeholder(&mut self, ctx: &egui::Context) {
        let open = crate::views::panel::bottom_panel(
            ctx,
            crate::views::panel::PanelConfig {
                id: "clip_editor_panel",
                resizable: true,
                default_height: 260.0,
                min_height: 80.0,
                max_height: 700.0,
                collapse_height: 120.0,
                handle_id: "clip-editor-panel",
                handle_tooltip: "Drag down to close",
            },
            |ui| {
                ui.label(
                    egui::RichText::new("Select an Arrangement Clip to edit.")
                        .color(theme::TEXT_MUTED),
                );
                true
            },
        );
        if !open {
            self.close_editor();
        }
    }
}

fn waveform_preview(
    audio: &AudioClipData,
    clip: &notwig_core::ClipEntity,
    runtime: &RuntimeView,
    map: &notwig_core::TempoMap,
    timeline: TimelineGrid,
    lanes: Rect,
) -> AudioWaveformPreview {
    let columns = usize::try_from(lanes.width().ceil().max(1.0) as u32).unwrap_or(1);
    let mut result = vec![AudioWaveformColumn::default(); columns];
    if audio.uses_slices() {
        for slice in &audio.slices {
            let asset_id = slice.asset_id.unwrap_or(audio.asset_id);
            let Some(waveform) = runtime.waveforms.get(&asset_id) else {
                continue;
            };
            let silent = map.samples_to_mus(slice.silent_prefix_samples);
            let gain = audio.gain_curve.as_ref().map(|curve| WaveformGain {
                curve,
                map: *map,
                local_start: slice.start + silent,
            });
            fill_waveform_columns(
                &mut result,
                waveform,
                timeline,
                lanes,
                clip.range.start + slice.start + silent,
                map.samples_to_mus(slice.audio_samples()),
                slice.source_start_sample,
                slice.source_end_sample,
                gain,
            );
        }
        return AudioWaveformPreview { columns: result };
    }
    let Some(waveform) = runtime.waveforms.get(&audio.asset_id) else {
        return AudioWaveformPreview { columns: result };
    };
    let gain = audio.gain_curve.as_ref().map(|curve| WaveformGain {
        curve,
        map: *map,
        local_start: TimeMus::zero(),
    });
    fill_waveform_columns(
        &mut result,
        waveform,
        timeline,
        lanes,
        clip.range.start,
        clip.range.length(),
        audio.source_start_sample,
        audio.source_end_sample,
        gain,
    );
    AudioWaveformPreview { columns: result }
}

#[allow(clippy::too_many_arguments)]
fn fill_waveform_columns(
    result: &mut [AudioWaveformColumn],
    waveform: &crate::waveform::AudioWaveform,
    timeline: TimelineGrid,
    lanes: Rect,
    start: TimeMus,
    duration: TimeMus,
    source_start: u64,
    source_end: u64,
    gain: Option<WaveformGain<'_>>,
) {
    if duration <= TimeMus::zero() || source_end <= source_start {
        return;
    }
    let x1 = timeline.x_for_beat(start, lanes.left());
    let x2 = timeline.x_for_beat(start + duration, lanes.left());
    if x2 <= x1 {
        return;
    }
    let x1 = x1.max(lanes.left());
    let x2 = x2.min(lanes.right());
    if x2 <= x1 {
        return;
    }
    let left_column = ((x1 - lanes.left()).floor() as usize).min(result.len());
    let right_column = ((x2 - lanes.left()).ceil() as usize).min(result.len());
    if right_column <= left_column {
        return;
    }
    let fraction = |x: f32| ((x - lanes.left()) / lanes.width().max(1.0)).clamp(0.0, 1.0);
    let f1 = fraction(x1);
    let f2 = fraction(x2);
    let span = f2 - f1;
    if span <= 0.0 {
        return;
    }
    let sub_start = source_start as f64 + f64::from(f1) * (source_end - source_start) as f64;
    let sub_end = source_start as f64 + f64::from(f2) * (source_end - source_start) as f64;
    let peaks = waveform.column_peaks(
        sub_start.round().max(0.0) as u64,
        sub_end.round().max(0.0) as u64,
        right_column - left_column,
    );
    let peak_span = (sub_end - sub_start).max(f64::EPSILON);
    for (index, peak) in peaks.into_iter().enumerate() {
        let center = sub_start
            + (index as f64 + 0.5) / f64::from((right_column - left_column) as u32) * peak_span;
        let (min, max) = match &gain {
            Some(gain) => (
                peak.min * gain.gain_at_frame(source_start, center),
                peak.max * gain.gain_at_frame(source_start, center),
            ),
            None => (peak.min, peak.max),
        };
        let column = &mut result[left_column + index];
        if min.abs() > column.min.abs() {
            column.min = min;
        }
        if max.abs() > column.max.abs() {
            column.max = max;
        }
    }
}

fn paint_audio_sub_editor_placeholder(ui: &egui::Ui, target: Rect) {
    let target = target.intersect(ui.clip_rect());
    ui.painter().with_clip_rect(target).text(
        target.center(),
        egui::Align2::CENTER_CENTER,
        "Extension sub-editor unavailable",
        egui::FontId::proportional(11.0),
        theme::TEXT_MUTED,
    );
}
