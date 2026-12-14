//! Device editor extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::state::AppUiState;
use crate::state::OpenedEditor;
use egui::emath::{Pos2, Rect, vec2};
use notwig_core::ProjectDoc;
use notwig_core::dsp::DeviceRegistry;
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiFont, UiTextStyle};
use std::sync::{Arc, Mutex};
use teilbar_ui::UiBuilder;
pub const DEVICE_PANEL_LEAF_PREFIX: &str = "notwig.core.device_panel:";
pub(crate) const DEVICE_CARD_HEIGHT: f32 = 220.0;
pub(crate) const DEVICE_PANEL_HEIGHT: f32 = 260.0;
pub(crate) const HANDLE_WIDTH: f32 = 32.0;

use crate::PACK;

use teilbar::prelude::*;

/// Draws the device editor.
#[teilbar_ext_trait]
pub trait DeviceEditor {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Point for the device editor. At most one implementation; none means use the host default.
#[teilbar_ext_point(PACK, DeviceEditor, count = 1)]
pub struct DeviceEditorEp;

/// Core implementation: draws the device editor directly with
/// the document, runtime, registry and UI state slices fetched through their extension points.
#[derive(Debug, Clone, Default)]
pub struct CoreDeviceEditor {
    view: Arc<Mutex<card::DeviceEditorView>>,
}

impl DeviceEditor for CoreDeviceEditor {
    async fn draw(
        &self,
        cx: &ExtensionContext,
        ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        let doc = crate::state::read::<notwig_core::ProjectDoc>(cx);
        let registry = crate::state::read::<notwig_core::dsp::DeviceRegistry>(cx);
        let mut ui_state = AppUiState {
            shell: crate::state::take::<crate::state::AppShellState>(cx),
            timeline: crate::state::take::<crate::state::AppTimelineState>(cx),
            ..Default::default()
        };
        let result = self.draw_region(&mut ui_state, &doc, &registry, ui);
        crate::state::store(cx, ui_state.shell);
        crate::state::store(cx, ui_state.timeline);
        Ok(result)
    }
}

/// Registers the device editor point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(DeviceEditorEp);
    pack.adds(DeviceEditorEp, CoreDeviceEditor::default);
}

pub(crate) mod browser;
pub(crate) mod card;
pub(crate) mod eq;
pub(crate) mod renderer;

pub(crate) use browser::DeviceBrowserState;

impl CoreDeviceEditor {
    pub(crate) fn draw_region(
        &self,
        state: &mut AppUiState,
        doc: &ProjectDoc,
        registry: &DeviceRegistry,
        mut ui: UiBuilder,
    ) -> UiBuilder {
        if state.shell.currently_opened != Some(OpenedEditor::DeviceEditor) {
            return ui;
        }
        let theme = Theme::default();
        let width = ui.available_size().x.max(1.0);
        let size = vec2(width, DEVICE_PANEL_HEIGHT);
        let mut panel = ui.stack(Padding::ZERO);
        panel.set_surface(notwig_ui::SurfaceStyle {
            fill: Some(theme.panel_light),
            ..Default::default()
        });
        panel.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, size),
            theme.panel_light,
            0.0,
        );

        let track = state
            .timeline
            .selection
            .primary_track()
            .and_then(|id| doc.tracks.get(&id));
        let Some(track) = track else {
            panel.label_with_style(
                "Select an Arrangement Lane to edit.",
                UiTextStyle {
                    font: UiFont::proportional(12.0),
                    color: theme.text_muted,
                },
            );
            panel.set_min_size(size);
            ui.add(panel);
            return ui;
        };
        let Some(chain) = doc.chains.get(&track.main_chain) else {
            panel.label_with_style(
                "Select an Arrangement Lane to edit.",
                UiTextStyle {
                    font: UiFont::proportional(12.0),
                    color: theme.text_muted,
                },
            );
            panel.set_min_size(size);
            ui.add(panel);
            return ui;
        };
        let chain_id = chain.id;

        let mut view = self
            .view
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut scroll_x = view.scroll_x;
        ui_scope!(panel.column(0.0, Padding::same(10.0)), {
            let list_width = width - 20.0;
            notwig_ui::widgets::horizontal_scroll_area(
                panel,
                "device.editor.scroll",
                &mut scroll_x,
                list_width,
                |content| {
                    card::device_chain(content, state, doc, registry, &mut view, chain_id, 0);
                },
            );
        });
        view.scroll_x = scroll_x;
        card::finish_device_drag(state, &mut view, ui.input());

        panel.set_min_size(size);
        ui.add(panel);
        ui
    }
}

/// Compatibility name for the inlined drawing helper.
#[derive(Debug, Clone, Copy, Default)]
pub struct BuilderDeviceEditorRegion;

impl BuilderDeviceEditorRegion {
    pub fn draw(
        &self,
        state: &mut AppUiState,
        doc: &ProjectDoc,
        registry: &DeviceRegistry,
        ui: UiBuilder,
    ) -> UiBuilder {
        CoreDeviceEditor::default().draw_region(state, doc, registry, ui)
    }
}
