use egui::{Pos2, Vec2};
use notwig_core::ProjectDoc;
use notwig_ext_core::CommandEffect;
use notwig_ext_core::{BottomPanelContext, BottomPanelFrame};

use crate::shell::intent::UiIntent;
use crate::shell::shell::AppUiState;
use crate::shell::theme;
use crate::shell::views::device_editor::panel_render::{paint_panel_frame_keyed, panel_input};
use crate::shell::views::device_editor::theme_snapshot;

/// Guest-leaf key prefix for an extension bottom panel's draw surface.
pub const EXTENSION_BOTTOM_PANEL_LEAF_PREFIX: &str = "notwig.core.extension_bottom_panel:";

impl AppUiState {
    /// Paints an extension bottom panel inside a builder guest-leaf rectangle.
    ///
    /// Extension panels are guest-rendered frames. The builder owns the panel
    /// chrome and layout; only the frame paint itself runs in this leaf.
    pub(crate) fn extension_bottom_panel_leaf(
        &mut self,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        panel_id: &str,
        rect: egui::Rect,
    ) {
        let size = rect.size().max(Vec2::new(320.0, 100.0));
        let rect = egui::Rect::from_min_size(rect.min, size);
        let painter = ctx
            .layer_painter(egui::LayerId::new(
                egui::Order::Middle,
                egui::Id::new(("extension-bottom-panel-leaf", panel_id)),
            ))
            .with_clip_rect(rect);
        let focused = ctx
            .input(|input| input.pointer.hover_pos())
            .is_some_and(|pos| rect.contains(pos));
        self.paint_extension_bottom_panel(ctx, &painter, doc, panel_id, rect, focused);
    }

    fn paint_extension_bottom_panel(
        &mut self,
        ctx: &egui::Context,
        painter: &egui::Painter,
        doc: &ProjectDoc,
        panel_id: &str,
        rect: egui::Rect,
        focused: bool,
    ) {
        let key = format!("bottom-panel:{panel_id}");
        let input = panel_input(ctx, rect, rect.size(), focused);
        let context = BottomPanelContext {
            panel_id: panel_id.to_owned(),
            revision: doc.revision,
            input,
            theme: theme_snapshot(),
        };
        let frame = self
            .bottom_panel_host
            .as_mut()
            .and_then(|host| host.draw_bottom_panel(panel_id, &context));
        let frame = match frame {
            Some(frame) if frame.validate().is_ok() => {
                self.last_extension_frames
                    .insert(key.clone(), frame.panel.clone());
                Some(frame)
            }
            _ => self
                .last_extension_frames
                .get(&key)
                .cloned()
                .map(|panel| BottomPanelFrame {
                    panel,
                    effect: CommandEffect::None,
                }),
        };
        let Some(frame) = frame else {
            painter.text(
                Pos2::new(rect.left() + 16.0, rect.center().y),
                egui::Align2::LEFT_CENTER,
                "Bottom panel unavailable.",
                egui::FontId::proportional(12.0),
                theme::TEXT_MUTED,
            );
            return;
        };
        paint_panel_frame_keyed(self, ctx, painter, &key, &frame.panel, rect);
        if focused {
            self.extension_panel_keyboard = true;
        }
        if !matches!(frame.effect, CommandEffect::None) {
            self.emit(UiIntent::ApplyExtensionEffect {
                revision: doc.revision,
                effect: frame.effect,
            });
        }
    }
}
