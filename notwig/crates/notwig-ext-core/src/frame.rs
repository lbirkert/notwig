//! Frame-scoped context for core pane extensions.
//!
//! Frame-scoped host state for extensions.
//!
//! Extensions may install a borrowed `CoreUiState` for the duration of a draw
//! and read it through [`core_ui_state`]. Use this only when the drawing
//! contract genuinely needs host state.

use std::cell::RefCell;

use teilbar_ext::ExtensionContext;
use teilbar_ext::ExtensionError;

thread_local! {
    static CURRENT_CX: RefCell<Option<ExtensionContext>> = const { RefCell::new(None) };
}

/// Runs `draw` with `cx` installed as the current frame context.
pub fn with_current_cx<R>(cx: ExtensionContext, draw: impl FnOnce() -> R) -> R {
    CURRENT_CX.with(|slot| {
        let previous = slot.borrow_mut().replace(cx);
        let result = draw();
        *slot.borrow_mut() = previous;
        result
    })
}

/// Returns the context installed for the current frame, if any.
#[must_use]
pub fn current_cx() -> Option<ExtensionContext> {
    CURRENT_CX.with(|slot| slot.borrow().clone())
}

/// Marker key for the host's borrowed UI frame state.
#[derive(Debug, Clone, Copy)]
pub struct CoreUiStateKey;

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

/// Runs a pane's drawing with the frame's `CoreUiState` installed.
///
/// This is the only state a core pane needs: host-owned data that cannot cross
/// the ABI boundary. All drawing happens in `draw` itself.
pub fn draw_with_core_state(
    ui: teilbar_ui::UiBuilder,
    draw: impl for<'a> FnOnce(
        &mut crate::shell::CoreUiState<'a>,
        teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ExtensionError>,
) -> Result<teilbar_ui::UiBuilder, ExtensionError> {
    let mut slot = Some(ui);
    let result = core_ui_state::<crate::shell::CoreUiState<'_>, _>(|state| {
        let taken = slot.take().expect("ui was already taken");
        draw(state, taken)
    });
    result.unwrap_or_else(|| Ok(slot.take().expect("ui was not taken")))
}
