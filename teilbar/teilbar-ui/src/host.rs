//! Host-owned UI state and painting for [`UiBuilder`](crate::UiBuilder).

use egui::{Context, Id, LayerId, Order, Rect};

use crate::ui_builder::UiFileDrag;
use crate::ui_layout::Scene;
use crate::{
    PointerButton, Renderer, TextState, UiAction, UiBuilder, UiCursor, UiInput, WindowState,
    default_assets, update_assets,
};

/// Persistent state owned by the host across UI frames.
#[derive(Debug, Default)]
pub struct UiHostState {
    /// Widget id currently captured by a drag.
    pub active_id: Option<String>,
    /// Widget id currently holding keyboard focus.
    pub focus_id: Option<String>,
    /// Per-widget text editing state.
    pub text_states: std::collections::BTreeMap<String, TextState>,
    /// Measured content height of scroll areas.
    pub scroll_metrics: std::collections::BTreeMap<String, f32>,
    /// Persistent window chrome state.
    pub window_states: std::collections::BTreeMap<String, WindowState>,
    /// Interactive widget ids in build order from the previous frame.
    pub focus_order: Vec<String>,
    /// Click replayed when press and release arrive in the same input snapshot.
    pub pending_click: Option<String>,
}

/// One painted UI frame.
#[derive(Debug, Clone)]
pub struct UiHostFrame {
    /// Actions emitted by the builder.
    pub actions: Vec<UiAction>,
    /// Guest-egui leaves that need compositing.
    pub leaves: Vec<(String, Rect)>,
    /// The placed scene that was painted.
    pub scene: Scene,
}

/// Paints a root [`UiBuilder`] tree and owns the host-side UI state.
pub struct UiHost {
    renderer: Renderer,
    state: UiHostState,
}

impl UiHost {
    /// Creates a host adapter for an egui context.
    #[must_use]
    pub fn new(context: Context) -> Self {
        let assets = default_assets(context.pixels_per_point());
        update_assets(assets);
        Self {
            renderer: Renderer::new(context),
            state: UiHostState::default(),
        }
    }

    /// Returns the persistent host state.
    #[must_use]
    pub const fn state(&self) -> &UiHostState {
        &self.state
    }

    /// Returns mutable host state.
    pub fn state_mut(&mut self) -> &mut UiHostState {
        &mut self.state
    }

    /// Returns whether a host texture is already registered under `key`.
    #[must_use]
    pub fn has_texture(&self, key: &str) -> bool {
        self.renderer.has_texture(key)
    }

    /// Uploads a host texture used by [`UiBuilder::paint_image`].
    pub fn register_texture(&self, key: impl Into<String>, image: egui::ColorImage) {
        self.renderer.register_texture(key, image);
    }

    /// Captures the current egui input as one builder input snapshot.
    #[must_use]
    pub fn input(context: &Context) -> UiInput {
        let wants_keyboard_input = context.wants_keyboard_input();
        context.input(|input| UiInput {
            pointer_pos: input.pointer.hover_pos(),
            pointer_down: input.pointer.any_down(),
            pointer_pressed: input.pointer.any_pressed(),
            pointer_released: input.pointer.any_released(),
            pointer_double_clicked: input
                .pointer
                .button_double_clicked(egui::PointerButton::Primary),
            pointer_buttons_down: pointer_buttons()
                .into_iter()
                .filter(|button| input.pointer.button_down(*button))
                .map(pointer_button)
                .collect(),
            pointer_button_pressed: pointer_buttons()
                .into_iter()
                .find(|button| input.pointer.button_pressed(*button))
                .map(pointer_button),
            pointer_button_released: pointer_buttons()
                .into_iter()
                .find(|button| input.pointer.button_released(*button))
                .map(pointer_button),
            pointer_button_double_clicked: pointer_buttons()
                .into_iter()
                .find(|button| input.pointer.button_double_clicked(*button))
                .map(pointer_button),
            pointer_press_origin: input.pointer.press_origin(),
            pointer_delta: input.pointer.delta(),
            scroll_delta: input.raw_scroll_delta,
            zoom_delta: input.zoom_delta(),
            wants_keyboard_input,
            pressed_keys: input
                .events
                .iter()
                .filter_map(|event| match event {
                    egui::Event::Key {
                        key, pressed: true, ..
                    } => Some(*key),
                    _ => None,
                })
                .collect(),
            hovered_files: input
                .raw
                .hovered_files
                .iter()
                .map(|file| UiFileDrag {
                    path: file.path.clone(),
                    name: file
                        .path
                        .as_ref()
                        .and_then(|path| path.file_name())
                        .map(|name| name.to_string_lossy().into_owned())
                        .unwrap_or_default(),
                    mime: file.mime.clone(),
                    bytes: None,
                })
                .collect(),
            dropped_files: input
                .raw
                .dropped_files
                .iter()
                .map(|file| UiFileDrag {
                    path: file.path.clone(),
                    name: file.name.clone(),
                    mime: file.mime.clone(),
                    bytes: file.bytes.clone(),
                })
                .collect(),
            active_id: None,
            focus_id: None,
            previous_focus_id: None,
            time: input.time,
            text: input
                .events
                .iter()
                .filter_map(|event| match event {
                    egui::Event::Text(text) => Some(text.as_str()),
                    _ => None,
                })
                .collect(),
            key_backspace: key_pressed(input, egui::Key::Backspace),
            key_enter: key_pressed(input, egui::Key::Enter),
            key_escape: key_pressed(input, egui::Key::Escape),
            key_tab: key_pressed(input, egui::Key::Tab),
            key_up: key_pressed(input, egui::Key::ArrowUp),
            key_down: key_pressed(input, egui::Key::ArrowDown),
            key_left: key_pressed(input, egui::Key::ArrowLeft),
            key_right: key_pressed(input, egui::Key::ArrowRight),
            key_home: key_pressed(input, egui::Key::Home),
            key_end: key_pressed(input, egui::Key::End),
            key_delete: key_pressed(input, egui::Key::Delete),
            key_space: key_pressed(input, egui::Key::Space),
            key_select_all: key_pressed_command(input, egui::Key::A),
            text_states: std::collections::BTreeMap::new(),
            scroll_metrics: std::collections::BTreeMap::new(),
            window_states: std::collections::BTreeMap::new(),
            drag_payload: None,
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
            shift: input.modifiers.shift,
            ctrl: input.modifiers.ctrl,
            alt: input.modifiers.alt,
            command: input.modifiers.command,
            viewport_maximized: input.viewport().maximized,
        })
    }

    /// Draws a root builder, paints the scene, and updates host state.
    pub fn show(
        &mut self,
        context: &Context,
        rect: Rect,
        draw: impl FnOnce(UiBuilder) -> UiBuilder,
    ) -> UiHostFrame {
        update_assets(default_assets(context.pixels_per_point()));
        let mut input = Self::input(context);
        let replay = self.state.pending_click.take();
        if let Some(id) = &replay {
            tracing::info!("ui: replaying collapsed click for {id}");
            input.pointer_released = true;
            input.active_id = Some(id.clone());
        } else {
            input.active_id.clone_from(&self.state.active_id);
        }
        let previous_focus_id = self.state.focus_id.clone();
        if input.key_tab {
            self.state.focus_id = advance_focus(
                &self.state.focus_order,
                self.state.focus_id.as_deref(),
                input.shift,
            );
        }
        let input = UiInput {
            active_id: input.active_id,
            focus_id: self.state.focus_id.clone(),
            previous_focus_id,
            text_states: self.state.text_states.clone(),
            scroll_metrics: self.state.scroll_metrics.clone(),
            window_states: self.state.window_states.clone(),
            ..input
        };
        let builder = UiBuilder::new(rect, input);
        let mut builder = draw(builder);
        let actions = builder.take_actions();
        let focus_request = builder.take_focus_request();
        let clipboard = builder.take_clipboard();
        let viewport_commands = builder.take_viewport_commands();
        let cursor = builder.take_cursor();
        self.state
            .text_states
            .clone_from(&builder.input().text_states);
        self.state
            .scroll_metrics
            .clone_from(&builder.input().scroll_metrics);
        self.state
            .window_states
            .clone_from(&builder.input().window_states);
        self.state.focus_order = builder.focusables().to_vec();
        let (pressed, released) =
            context.input(|input| (input.pointer.any_pressed(), input.pointer.any_released()));
        if replay.is_none() {
            if pressed {
                self.state.active_id = actions
                    .iter()
                    .find(|action| !action.id.contains(".auto."))
                    .or_else(|| actions.last())
                    .map(|action| action.id.clone());
            }
            if released {
                self.state.active_id = None;
            }
            if pressed && released {
                self.state.pending_click = actions
                    .iter()
                    .find(|action| !action.id.contains(".auto."))
                    .or_else(|| actions.last())
                    .map(|action| action.id.clone());
                if let Some(id) = &self.state.pending_click {
                    tracing::info!("ui: queued click replay for {id}");
                    context.request_repaint();
                }
            }
        }
        if let Some(focus) = focus_request {
            if focus.contains(".auto.") {
                // Auto ids are generated for widgets that did not name
                // themselves; an explicit action id wins when one exists.
                if pressed && self.state.active_id.is_some() {
                    self.state.focus_id = self.state.active_id.clone();
                }
            } else {
                self.state.focus_id = Some(focus);
            }
        }
        if let Some(cursor) = cursor {
            context.set_cursor_icon(ui_cursor(cursor));
        }
        if let Some(clipboard) = clipboard {
            context.copy_text(clipboard);
        }
        for command in viewport_commands {
            match command {
                crate::UiViewportCommand::StartDrag => {
                    context.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
                crate::UiViewportCommand::SetMaximized(maximized) => {
                    context.send_viewport_cmd(egui::ViewportCommand::Maximized(maximized));
                }
            }
        }
        let scene = self.renderer.layout(&builder.finish(), rect.size());
        let painter =
            context.layer_painter(LayerId::new(Order::Background, Id::new("teilbar.ui_host")));
        self.renderer.paint(&scene, &painter);
        let leaves = scene
            .guest_leaves()
            .map(|(key, rect)| (key.to_owned(), rect))
            .collect();
        UiHostFrame {
            actions,
            leaves,
            scene,
        }
    }
}

fn key_pressed(input: &egui::InputState, key: egui::Key) -> bool {
    input.events.iter().any(|event| {
        matches!(
            event,
            egui::Event::Key {
                key: event_key,
                pressed: true,
                ..
            } if *event_key == key
        )
    })
}

fn key_pressed_command(input: &egui::InputState, key: egui::Key) -> bool {
    input.events.iter().any(|event| {
        matches!(
            event,
            egui::Event::Key {
                key: event_key,
                pressed: true,
                modifiers: egui::Modifiers { command: true, .. },
                ..
            } if *event_key == key
        )
    })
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

fn pointer_buttons() -> [egui::PointerButton; 5] {
    [
        egui::PointerButton::Primary,
        egui::PointerButton::Secondary,
        egui::PointerButton::Middle,
        egui::PointerButton::Extra1,
        egui::PointerButton::Extra2,
    ]
}

fn pointer_button(button: egui::PointerButton) -> PointerButton {
    match button {
        egui::PointerButton::Primary => PointerButton::Primary,
        egui::PointerButton::Secondary => PointerButton::Secondary,
        egui::PointerButton::Middle => PointerButton::Middle,
        egui::PointerButton::Extra1 => PointerButton::Extra1,
        egui::PointerButton::Extra2 => PointerButton::Extra2,
    }
}

/// Maps a builder cursor request onto an egui cursor icon.
pub fn ui_cursor(cursor: UiCursor) -> egui::CursorIcon {
    match cursor {
        UiCursor::Default => egui::CursorIcon::Default,
        UiCursor::PointingHand => egui::CursorIcon::PointingHand,
        UiCursor::ResizeHorizontal => egui::CursorIcon::ResizeHorizontal,
        UiCursor::ResizeVertical => egui::CursorIcon::ResizeVertical,
        UiCursor::Text => egui::CursorIcon::Text,
        UiCursor::Grab => egui::CursorIcon::Grab,
        UiCursor::Grabbing => egui::CursorIcon::Grabbing,
    }
}
