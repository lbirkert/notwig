//! Host adapter for the extension-owned UI tree.
//!
//! The host builds the frame input, invokes only [`AppExtension::draw`], paints
//! the returned scene, renders guest leaves, and drains the frame actions.

use egui::{Context, Id, LayerId, Order, Rect};
use notwig_contracts::{AppExtension, UiAction, UiBuilder, UiInput, block_on};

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
            pointer_double_clicked: input
                .pointer
                .button_double_clicked(egui::PointerButton::Primary),
            pointer_delta: input.pointer.delta(),
            // Use the raw wheel delta only. Mixing in egui's smoothed delta
            // replays the same gesture over later frames and causes overscroll jitter.
            scroll_delta: input.raw_scroll_delta,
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
            key_left: input.events.iter().any(|event| {
                matches!(
                    event,
                    egui::Event::Key {
                        key: egui::Key::ArrowLeft,
                        pressed: true,
                        ..
                    }
                )
            }),
            key_right: input.events.iter().any(|event| {
                matches!(
                    event,
                    egui::Event::Key {
                        key: egui::Key::ArrowRight,
                        pressed: true,
                        ..
                    }
                )
            }),
            key_home: input.events.iter().any(|event| {
                matches!(
                    event,
                    egui::Event::Key {
                        key: egui::Key::Home,
                        pressed: true,
                        ..
                    }
                )
            }),
            key_end: input.events.iter().any(|event| {
                matches!(
                    event,
                    egui::Event::Key {
                        key: egui::Key::End,
                        pressed: true,
                        ..
                    }
                )
            }),
            key_delete: input.events.iter().any(|event| {
                matches!(
                    event,
                    egui::Event::Key {
                        key: egui::Key::Delete,
                        pressed: true,
                        ..
                    }
                )
            }),
            key_space: input.events.iter().any(|event| {
                matches!(
                    event,
                    egui::Event::Key {
                        key: egui::Key::Space,
                        pressed: true,
                        ..
                    }
                )
            }),
            key_select_all: input.events.iter().any(|event| {
                matches!(
                    event,
                    egui::Event::Key {
                        key: egui::Key::A,
                        pressed: true,
                        modifiers: egui::Modifiers { command: true, .. },
                        ..
                    }
                )
            }),
            clipboard_paste: input.events.iter().find_map(|event| match event {
                egui::Event::Paste(text) => Some(text.clone()),
                _ => None,
            }),
            clipboard_copy: input.events.iter().any(|event| {
                matches!(
                    event,
                    egui::Event::Copy
                        | egui::Event::Key {
                            key: egui::Key::C,
                            pressed: true,
                            modifiers: egui::Modifiers { command: true, .. },
                            ..
                        }
                )
            }),
            clipboard_cut: input.events.iter().any(|event| {
                matches!(
                    event,
                    egui::Event::Cut
                        | egui::Event::Key {
                            key: egui::Key::X,
                            pressed: true,
                            modifiers: egui::Modifiers { command: true, .. },
                            ..
                        }
                )
            }),
            text_states: std::collections::BTreeMap::new(),
            scroll_metrics: std::collections::BTreeMap::new(),
            shift: input.modifiers.shift,
            ctrl: input.modifiers.ctrl,
            alt: input.modifiers.alt,
            command: input.modifiers.command,
            ..Default::default()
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
        notwig_ext_core::update_ui_assets(context.pixels_per_point());
        let input = Self::input(context);
        if input.key_tab {
            state.ui.ui_focus_id = advance_focus(
                &state.ui.ui_focus_order,
                state.ui.ui_focus_id.as_deref(),
                input.shift,
            );
        }
        let input = UiInput {
            active_id: state.ui.ui_active_id.clone(),
            focus_id: state.ui.ui_focus_id.clone(),
            text_states: state.ui.ui_text_states.clone(),
            scroll_metrics: state.ui.ui_scroll_metrics.clone(),
            ..input
        };
        let builder = UiBuilder::new(rect, input);
        let mut builder = match block_on(app.draw_with(state, builder)) {
            Ok(builder) => builder,
            Err(_error) => UiBuilder::new(rect, UiInput::default()),
        };
        let actions = builder.take_actions();
        let focus_request = builder.take_focus_request();
        let clipboard = builder.take_clipboard();
        let cursor = builder.take_cursor();
        state
            .ui
            .ui_text_states
            .clone_from(&builder.input().text_states);
        state
            .ui
            .ui_scroll_metrics
            .clone_from(&builder.input().scroll_metrics);
        let scene = self.renderer.layout(&builder.finish(), rect.size());
        let (pressed, released) =
            context.input(|input| (input.pointer.any_pressed(), input.pointer.any_released()));
        if pressed {
            state.ui.ui_active_id = actions
                .iter()
                .find(|action| !action.id.contains(".auto."))
                .or_else(|| actions.last())
                .map(|action| action.id.clone());
        }
        if released {
            state.ui.ui_active_id = None;
        }
        if let Some(focus) = focus_request {
            if focus.contains(".auto.") {
                if pressed && state.ui.ui_active_id.is_some() {
                    state.ui.ui_focus_id.clone_from(&state.ui.ui_active_id);
                }
            } else {
                state.ui.ui_focus_id = Some(focus);
            }
        }
        if let Some(cursor) = cursor {
            context.set_cursor_icon(ui_cursor(cursor));
        }
        if let Some(clipboard) = clipboard {
            context.copy_text(clipboard);
        }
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

/// Advances keyboard focus through `order`.
#[must_use]
pub fn advance_focus(order: &[String], current: Option<&str>, backwards: bool) -> Option<String> {
    if order.is_empty() {
        return None;
    }
    let index = current.and_then(|current| order.iter().position(|id| id == current));
    let next = match (index, backwards) {
        (Some(index), false) => (index + 1) % order.len(),
        (Some(0) | None, true) => order.len() - 1,
        (Some(index), true) => index - 1,
        (None, false) => 0,
    };
    Some(order[next].clone())
}

pub(crate) fn ui_cursor(cursor: notwig_ext_core::UiCursor) -> egui::CursorIcon {
    match cursor {
        notwig_ext_core::UiCursor::Default => egui::CursorIcon::Default,
        notwig_ext_core::UiCursor::PointingHand => egui::CursorIcon::PointingHand,
        notwig_ext_core::UiCursor::ResizeHorizontal => egui::CursorIcon::ResizeHorizontal,
        notwig_ext_core::UiCursor::ResizeVertical => egui::CursorIcon::ResizeVertical,
        notwig_ext_core::UiCursor::Text => egui::CursorIcon::Text,
        notwig_ext_core::UiCursor::Grab => egui::CursorIcon::Grab,
        notwig_ext_core::UiCursor::Grabbing => egui::CursorIcon::Grabbing,
    }
}
