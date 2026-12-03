//! Builder-based sidebar/info region.

use egui::emath::{Pos2, Rect, vec2};
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiFont, UiTextStyle};

use crate::regions::SidebarRegion;
use crate::ui_state::CoreUiState;
use notwig_ext_api::{ExtensionError, Task, UiBuilder};

/// Sidebar region drawn with `UiBuilder`.
#[derive(Clone, Copy, Default)]
pub struct BuilderSidebarRegion;

impl SidebarRegion for BuilderSidebarRegion {
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        mut ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>> {
        let theme = Theme::default();
        let width = ui.available_size().x.min(250.0);
        let height = ui.available_size().y.max(1.0);
        let size = vec2(width, height);
        let mut panel = ui.stack(Padding::ZERO);
        panel.rect_filled(
            Rect::from_min_size(Pos2::ZERO, size),
            theme.panel_light,
            0.0,
        );
        let mut column = panel.column(6.0, Padding::same(8.0));
        content(&mut column, state, theme);
        panel.add(column);
        ui.add(panel);
        Task::ready(Ok(ui))
    }
}

fn heading(theme: Theme) -> UiTextStyle {
    UiTextStyle {
        font: UiFont::proportional(14.0),
        color: theme.text,
    }
}

fn muted(theme: Theme) -> UiTextStyle {
    UiTextStyle {
        font: UiFont::proportional(11.0),
        color: theme.text_muted,
    }
}

fn content(ui: &mut UiBuilder, state: &mut CoreUiState<'_>, theme: Theme) {
    let selection = &state.ui.state.selection;
    if let Some(track_id) = selection.primary_track()
        && let Some(track) = state.doc.tracks.get(&track_id)
    {
        ui.label_with_style(track.name.clone(), heading(theme));
        ui.label_with_style(format!("{:?}", track.kind), muted(theme));
        ui.separator();
        ui.label_with_style(
            format!("Volume {:.1} dB", track.mixer.volume_db.0),
            muted(theme),
        );
        ui.label_with_style(format!("Pan {:+.2}", track.mixer.pan.0), muted(theme));
        ui.label_with_style(
            if track.mixer.mute { "Muted" } else { "Audible" },
            muted(theme),
        );
        if !track.comment.is_empty() {
            ui.separator();
            ui.label_with_style(track.comment.clone(), muted(theme));
        }
        return;
    }
    if let Some(device_id) = selection.primary_device()
        && let Some(device) = state.doc.devices.get(&device_id)
    {
        ui.label_with_style(
            device
                .name
                .clone()
                .unwrap_or_else(|| device.type_id.clone()),
            heading(theme),
        );
        ui.label_with_style(device.type_id.clone(), muted(theme));
        ui.label_with_style(
            if device.bypass { "Bypassed" } else { "Active" },
            muted(theme),
        );
        return;
    }
    if let Some(clip_id) = selection.primary_clip()
        && let Some(clip) = state.doc.arranger.clips.get(&clip_id)
    {
        ui.label_with_style(
            clip.name
                .clone()
                .unwrap_or_else(|| format!("{:?}", clip.kind)),
            heading(theme),
        );
        ui.label_with_style(inspect_range(clip.range), muted(theme));
        ui.label_with_style(if clip.muted { "Muted" } else { "Audible" }, muted(theme));
        return;
    }
    if let Some(time) = &selection.time {
        ui.label_with_style("Time Selection", heading(theme));
        ui.label_with_style(inspect_range(time.range), muted(theme));
        ui.label_with_style(format!("{} track(s)", time.tracks.len()), muted(theme));
        return;
    }
    ui.label_with_style(
        "No selection. Click a track, clip, or device.",
        muted(theme),
    );
}

fn inspect_range(range: notwig_core::RangeMus) -> String {
    format!(
        "{:.3} – {:.3} beats",
        range.start.as_f64(),
        range.end.as_f64()
    )
}
