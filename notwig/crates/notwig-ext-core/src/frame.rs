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
