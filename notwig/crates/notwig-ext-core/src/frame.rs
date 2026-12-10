//! Frame-scoped context for core pane extensions.
//!
//! The host publishes an [`UiFrameState`] snapshot into the runtime's
//! [`SharedState`] and installs the current [`Cx`] for the frame. Pane
//! implementations read both through `Cx::state` and `current_cx`, so their
//! drawing goes through their extension point instead of a host callback.

use std::cell::RefCell;

use serde::{Deserialize, Serialize};
use teilbar_ext::Cx;

thread_local! {
    static CURRENT_CX: RefCell<Option<Cx>> = const { RefCell::new(None) };
}

/// Runs `draw` with `cx` installed as the current frame context.
pub fn with_current_cx<R>(cx: Cx, draw: impl FnOnce() -> R) -> R {
    CURRENT_CX.with(|slot| {
        let previous = slot.borrow_mut().replace(cx);
        let result = draw();
        *slot.borrow_mut() = previous;
        result
    })
}

/// Returns the context installed for the current frame, if any.
#[must_use]
pub fn current_cx() -> Option<Cx> {
    CURRENT_CX.with(|slot| slot.borrow().clone())
}

/// Serialized snapshot of the host state a core pane may need to draw.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UiFrameState {
    /// Project name shown in the app bar.
    pub project_name: String,
    /// Project tempo.
    pub tempo_bpm: f32,
    /// Whether transport is running.
    pub playing: bool,
    /// Playhead position in beats.
    pub playhead_beats: f64,
    /// Current CPU load percentage, when available.
    pub cpu_load: Option<f32>,
    /// Current status line.
    pub status: Option<String>,
    /// Readout of the running audio engine.
    pub engine_readout: String,
    /// Whether the sidebar is shown.
    pub show_info: bool,
    /// Whether the command palette is open.
    pub show_command_palette: bool,
}

/// Marker key for the host's borrowed UI frame state.
#[derive(Debug, Clone, Copy)]
pub struct CoreUiStateKey;

/// Draws one pane using host state that cannot cross the ABI boundary.
///
/// Implementations are published by the host in [`PaneDrawers`] and invoked by
/// the default pane extensions through their Teilbar points.
pub trait PaneDrawer: Send + Sync {
    fn draw(&self, ui: &mut teilbar_ui::UiBuilder);
}

/// Registered host drawers, keyed by pane.
#[derive(Clone, Default)]
pub struct PaneDrawers {
    pub sidebar: Option<std::sync::Arc<dyn PaneDrawer>>,
    pub arranger: Option<std::sync::Arc<dyn PaneDrawer>>,
    pub audio_editor: Option<std::sync::Arc<dyn PaneDrawer>>,
    pub midi_editor: Option<std::sync::Arc<dyn PaneDrawer>>,
    pub device_editor: Option<std::sync::Arc<dyn PaneDrawer>>,
    pub automation_editor: Option<std::sync::Arc<dyn PaneDrawer>>,
    pub windows: Option<std::sync::Arc<dyn PaneDrawer>>,
    pub extension_bottom_panel: Option<std::sync::Arc<dyn PaneDrawer>>,
    pub app_bar: Option<std::sync::Arc<dyn PaneDrawer>>,
    pub top_bar: Option<std::sync::Arc<dyn PaneDrawer>>,
    pub status_bar: Option<std::sync::Arc<dyn PaneDrawer>>,
    pub command_palette: Option<std::sync::Arc<dyn PaneDrawer>>,
}

/// Installs a borrowed host state pointer for the duration of `draw`.
///
/// The pointer must remain valid until `draw` returns. This form lets hosts
/// keep using the state directly inside `draw`.
pub fn with_core_ui_state_ptr<R>(ptr: *mut (), draw: impl FnOnce() -> R) -> R {
    teilbar_ext::scoped::with_scoped_ptr(std::any::TypeId::of::<CoreUiStateKey>(), ptr, draw)
}

/// Installs a borrowed host state value for the duration of `draw`.
pub fn with_core_ui_state<T, R>(state: &mut T, draw: impl FnOnce() -> R) -> R
where
    T: teilbar_ext::Scoped,
{
    let ptr = state.scoped_ptr();
    teilbar_ext::scoped::with_scoped_ptr(std::any::TypeId::of::<CoreUiStateKey>(), ptr, draw)
}

/// Reads the borrowed host state installed by [`with_core_ui_state`].
pub fn core_ui_state<T, R>(draw: impl FnOnce(&mut T) -> R) -> Option<R> {
    teilbar_ext::scoped::scoped_mut(std::any::TypeId::of::<CoreUiStateKey>(), draw)
}
