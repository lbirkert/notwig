//! Wire types for host-owned extension UI building.

use serde::{Deserialize, Serialize};

use crate::context::ThemeSnapshot;

/// Opaque host builder token. The host constructs it; extensions only pass it on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct UiHandle {
    builder: u64,
    generation: u32,
}

impl UiHandle {
    /// Host-only constructor.
    #[doc(hidden)]
    #[must_use]
    pub const fn new(builder: u64, generation: u32) -> Self {
        Self {
            builder,
            generation,
        }
    }

    #[must_use]
    pub const fn builder(self) -> u64 {
        self.builder
    }

    #[must_use]
    pub const fn generation(self) -> u32 {
        self.generation
    }
}

/// Container kind opened by [`UiOp::Begin`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiLayout {
    Column,
    Row,
    Stack,
    ScrollVertical,
    ScrollHorizontal,
}

/// One host-owned UI builder operation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum UiOp {
    Begin {
        layout: UiLayout,
        gap: f32,
        padding: [f32; 4],
    },
    End,
    Label {
        text: String,
    },
    Separator,
    Spacer {
        size: [f32; 2],
    },
    Button {
        id: String,
        label: String,
        enabled: bool,
    },
    GuestEgui {
        key: String,
        size: [f32; 2],
    },
}

impl UiOp {
    /// Validates text and nested payloads for one op.
    pub fn validate(&self) -> Result<(), String> {
        match self {
            Self::Begin { gap, padding, .. } => {
                if !gap.is_finite() || padding.iter().any(|v| !v.is_finite()) {
                    return Err("invalid layout geometry".into());
                }
            }
            Self::Label { text } => {
                if text.len() > 64 * 1024 {
                    return Err("label text is too long".into());
                }
            }
            Self::Button { id, label, .. } => {
                if id.is_empty() || id.len() > 256 {
                    return Err("button id is invalid".into());
                }
                if label.len() > 64 * 1024 {
                    return Err("button label is too long".into());
                }
            }
            Self::Spacer { size } | Self::GuestEgui { size, .. } => {
                if size.iter().any(|v| !v.is_finite() || *v < 0.0) {
                    return Err("invalid size".into());
                }
            }
            Self::Separator | Self::End => {}
        }
        Ok(())
    }
}

/// Bounded per-surface context supplied to an extension draw call.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UiContext {
    pub revision: u64,
    pub size: [f32; 2],
    pub theme: ThemeSnapshot,
    #[serde(default)]
    pub data: Vec<u8>,
}

impl UiContext {
    pub fn validate(&self) -> Result<(), String> {
        if self.size[0] < 0.0 || self.size[1] < 0.0 || self.size.iter().any(|v| !v.is_finite()) {
            return Err("invalid surface size".into());
        }
        if self.data.len() > 64 * 1024 {
            return Err("surface data is too large".into());
        }
        Ok(())
    }
}
