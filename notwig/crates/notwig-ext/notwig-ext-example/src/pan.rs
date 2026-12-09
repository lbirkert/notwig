//! Extension-drawn clip pan sub-editor.

use std::collections::{BTreeMap, BTreeSet};

use notwig_contracts::{
    AudioSubEditorContext, AudioSubEditorDescriptor, AudioSubEditorResponse, CommandEdit,
    CommandEffect, notwig_ext_impl,
};
use notwig_core::Curve;

/// Clip pan sub-editor id.
pub const PAN_SUB_EDITOR_ID: &str = "notwig.ext.example.pan";

/// Returns the clip-pan sub-editor metadata.
#[must_use]
pub fn descriptor() -> AudioSubEditorDescriptor {
    AudioSubEditorDescriptor {
        id: PAN_SUB_EDITOR_ID.into(),
        title: "Clip Pan".into(),
        category: "Audio".into(),
        order: 10,
        extension_id: None,
    }
}

#[derive(Default)]
struct PanState {
    selected: BTreeSet<usize>,
    time_selection: Option<notwig_core::RangeMus>,
    state: notwig_contracts::extension_ui::LineEditorState,
}

/// Extension-drawn clip pan sub-editor.
#[derive(Default)]
pub struct PanSubEditor {
    states: BTreeMap<notwig_core::ClipId, PanState>,
}

impl PanSubEditor {
    pub fn new() -> Self {
        Self::default()
    }
}

#[notwig_ext_impl(notwig_contracts::AudioSubEditorExtension)]
impl PanSubEditor {
    pub fn descriptor(&self) -> AudioSubEditorDescriptor {
        descriptor()
    }

    pub fn draw(
        &mut self,
        ui: &mut notwig_contracts::egui::Ui,
        context: &AudioSubEditorContext,
    ) -> AudioSubEditorResponse {
        let state = self.states.entry(context.clip_id).or_default();
        render(ui, context, state)
    }
}

fn render(
    ui: &mut notwig_contracts::egui::Ui,
    context: &AudioSubEditorContext,
    state: &mut PanState,
) -> AudioSubEditorResponse {
    let mut curve = context.clip.pan_curve.clone().unwrap_or_default();
    let edit = notwig_contracts::extension_ui::apply_curve_edit_actions(
        &mut curve,
        &mut state.selected,
        &mut state.time_selection,
        &context.actions,
        &context.clipboard,
    );
    let timeline = notwig_contracts::extension_ui::TimelineGrid {
        start: context.viewport_start - context.clip_range.start,
        pixels_per_beat: context.pixels_per_beat,
        bar_length: context.bar_length,
        beat_length: context.beat_length,
        step: context.grid,
        snap_enabled: context.snap_enabled,
    };
    let config = notwig_contracts::extension_ui::LineEditorConfig {
        value_min: -1.0,
        value_max: 1.0,
        baseline: Some(0.0),
        fill_baseline: Some(0.0),
        min_time: None,
        max_time: None,
        format_value: Some(format_pan),
    };
    let rect = notwig_contracts::egui::Rect::from_min_size(
        notwig_contracts::egui::Pos2::ZERO,
        notwig_contracts::egui::vec2(context.width, context.height),
    );
    let response = notwig_contracts::extension_ui::show_with_background(
        ui,
        rect,
        notwig_contracts::egui::Id::new((
            "notwig.audio-sub-editor",
            context.editor_id.as_str(),
            context.clip_id,
        )),
        timeline,
        &config,
        &mut curve,
        &mut state.selected,
        &mut state.time_selection,
        &mut state.state,
        &mut |ui, _curve| {
            notwig_contracts::extension_ui::draw_waveform_preview(
                ui.painter(),
                rect,
                &context.waveform,
            );
        },
    );
    let effect = if edit.changed || response.committed {
        pan_effect(context, &curve)
    } else {
        CommandEffect::None
    };
    AudioSubEditorResponse {
        effect,
        clipboard: edit.copied,
    }
}

fn pan_effect(context: &AudioSubEditorContext, curve: &Curve) -> CommandEffect {
    CommandEffect::Apply {
        edits: vec![CommandEdit::AudioCurves {
            clip_id: context.clip_id,
            gain_curve: None,
            pan_curve: Some(Some(curve.clone())),
        }],
        ui: Vec::new(),
    }
}

fn format_pan(value: f64) -> String {
    let amount = (value.clamp(-1.0, 1.0).abs() * 100.0).round() as i32;
    if amount == 0 {
        "C".into()
    } else if value < 0.0 {
        format!("L{amount}")
    } else {
        format!("R{amount}")
    }
}
