//! Host adapter for the extension-owned UI tree.
//!
//! The host builds the frame input, invokes only [`AppExtension::draw`], paints
//! the returned scene, renders guest leaves, and drains the frame actions.

use egui::{Context, Id, LayerId, Order, Rect};
use notwig_ext_api::{AppExtension, UiAction, UiBuilder, UiInput, block_on};

use crate::ui_renderer::Renderer;

/// Paints the root extension's UI tree into a host rectangle.
pub struct UiHost {
    renderer: Renderer,
}

impl UiHost {
    /// Creates a host adapter for the given egui context.
    #[must_use]
    pub fn new(context: Context) -> Self {
        Self {
            renderer: Renderer::new(context),
        }
    }

    /// Captures the current egui input as one builder input snapshot.
    #[must_use]
    pub fn input(context: &Context) -> UiInput {
        context.input(|input| UiInput {
            pointer_pos: input.pointer.hover_pos(),
            pointer_down: input.pointer.any_down(),
            pointer_pressed: input.pointer.any_pressed(),
            pointer_released: input.pointer.any_released(),
            pointer_delta: input.pointer.delta(),
            scroll_delta: input.smooth_scroll_delta,
            active_id: None,
            focus_id: None,
            time: input.time,
            text: input
                .events
                .iter()
                .filter_map(|event| match event {
                    egui::Event::Text(text) => Some(text.as_str()),
                    _ => None,
                })
                .collect(),
            key_backspace: input.events.iter().any(|event| {
                matches!(
                    event,
                    egui::Event::Key {
                        key: egui::Key::Backspace,
                        pressed: true,
                        ..
                    }
                )
            }),
            key_enter: input.events.iter().any(|event| {
                matches!(
                    event,
                    egui::Event::Key {
                        key: egui::Key::Enter,
                        pressed: true,
                        ..
                    }
                )
            }),
            key_escape: input.events.iter().any(|event| {
                matches!(
                    event,
                    egui::Event::Key {
                        key: egui::Key::Escape,
                        pressed: true,
                        ..
                    }
                )
            }),
            key_tab: input.events.iter().any(|event| {
                matches!(
                    event,
                    egui::Event::Key {
                        key: egui::Key::Tab,
                        pressed: true,
                        ..
                    }
                )
            }),
            key_up: input.events.iter().any(|event| {
                matches!(
                    event,
                    egui::Event::Key {
                        key: egui::Key::ArrowUp,
                        pressed: true,
                        ..
                    }
                )
            }),
            key_down: input.events.iter().any(|event| {
                matches!(
                    event,
                    egui::Event::Key {
                        key: egui::Key::ArrowDown,
                        pressed: true,
                        ..
                    }
                )
            }),
            shift: input.modifiers.shift,
            ctrl: input.modifiers.ctrl,
            alt: input.modifiers.alt,
            command: input.modifiers.command,
        })
    }

    /// Draws the core extension with borrowed application state.
    pub fn draw_core(
        &self,
        context: &Context,
        rect: Rect,
        app: &notwig_ext_core::AppExtension,
        state: &mut notwig_ext_core::CoreUiState<'_>,
    ) -> (
        Vec<UiAction>,
        Vec<(String, Rect)>,
        notwig_ext_core::ui_layout::Scene,
    ) {
        let input = Self::input(context);
        let builder = UiBuilder::new(rect, input);
        let mut builder = match block_on(app.draw_with(state, builder)) {
            Ok(builder) => builder,
            Err(_error) => UiBuilder::new(rect, UiInput::default()),
        };
        let actions = builder.take_actions();
        let scene = self.renderer.layout(&builder.finish(), rect.size());
        let leaves = scene
            .guest_leaves()
            .map(|(key, rect)| (key.to_owned(), rect))
            .collect();
        (actions, leaves, scene)
    }

    /// Paints a laid-out application scene.
    pub fn paint_scene(&self, context: &Context, scene: &notwig_ext_core::ui_layout::Scene) {
        let painter =
            context.layer_painter(LayerId::new(Order::Background, Id::new("notwig.ui_host")));
        self.renderer.paint(scene, &painter);
    }

    /// Draws the root extension, renders guest leaves, and returns actions.
    pub fn draw(
        &self,
        context: &Context,
        rect: Rect,
        app: &dyn AppExtension,
        mut render_guest: impl FnMut(&str, Rect),
    ) -> Vec<UiAction> {
        let input = Self::input(context);
        let builder = UiBuilder::new(rect, input);
        let mut builder = match block_on(app.draw(builder)) {
            Ok(builder) => builder,
            Err(_error) => UiBuilder::new(rect, UiInput::default()),
        };
        let actions = builder.take_actions();
        let scene = self.renderer.layout(&builder.finish(), rect.size());
        let painter =
            context.layer_painter(LayerId::new(Order::Background, Id::new("notwig.ui_host")));
        self.renderer.paint(&scene, &painter);
        for (key, leaf_rect) in scene.guest_leaves() {
            render_guest(key, leaf_rect);
        }
        actions
    }
}
