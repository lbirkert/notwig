use serde::{Deserialize, Serialize};

use super::cursor::CursorIcon;

/// A host-side action requested by an extension panel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PanelAction {
    /// Set a parameter using its normalized `0..=1` value.
    SetParamNormalized {
        /// Parameter to change.
        param_id: String,
        /// Normalized value.
        norm: f32,
    },
    /// Set a parameter to an exact value.
    SetParamValue {
        /// Parameter to change.
        param_id: String,
        /// Exact value.
        value: f64,
    },
    /// Request a cursor icon for the panel surface.
    SetCursor {
        /// Requested cursor.
        cursor: CursorIcon,
    },
    /// Request another UI frame.
    RequestRepaint,
}

pub(crate) fn validate_action(action: &PanelAction) -> Result<(), &'static str> {
    match action {
        PanelAction::SetParamNormalized { norm, .. } => {
            if norm.is_finite() {
                Ok(())
            } else {
                Err("normalized value is not finite")
            }
        }
        PanelAction::SetParamValue { value, .. } => {
            if value.is_finite() {
                Ok(())
            } else {
                Err("parameter value is not finite")
            }
        }
        PanelAction::SetCursor { .. } | PanelAction::RequestRepaint => Ok(()),
    }
}
