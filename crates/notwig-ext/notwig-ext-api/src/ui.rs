//! Wire types for host-owned extension UI building.

use serde::{Deserialize, Serialize};

use crate::context::ThemeSnapshot;
use crate::extension_point::ExtensionPoint;
use crate::rpc::ExtensionError;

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

/// Padding in points, in visual order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UiPadding {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}

impl UiPadding {
    pub const ZERO: Self = Self {
        left: 0.0,
        right: 0.0,
        top: 0.0,
        bottom: 0.0,
    };

    #[must_use]
    pub const fn all(value: f32) -> Self {
        Self {
            left: value,
            right: value,
            top: value,
            bottom: value,
        }
    }

    pub fn validate(self) -> Result<(), String> {
        if [self.left, self.right, self.top, self.bottom]
            .iter()
            .any(|v| !v.is_finite() || *v < 0.0)
        {
            return Err("invalid layout padding".into());
        }
        Ok(())
    }
}

/// Container kind opened by [`UiOp::Begin`].
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum UiLayout {
    Column { gap: f32, padding: UiPadding },
    Row { gap: f32, padding: UiPadding },
    Stack { padding: UiPadding },
    ScrollVertical,
    ScrollHorizontal,
}

impl UiLayout {
    pub fn validate(self) -> Result<(), String> {
        match self {
            Self::Column { gap, padding } | Self::Row { gap, padding } => {
                if !gap.is_finite() || gap < 0.0 {
                    return Err("invalid layout gap".into());
                }
                padding.validate()?;
            }
            Self::Stack { padding } => padding.validate()?,
            Self::ScrollVertical | Self::ScrollHorizontal => {}
        }
        Ok(())
    }
}

/// One host-owned UI builder operation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum UiOp {
    Begin {
        layout: UiLayout,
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
            Self::Begin { layout } => layout.validate()?,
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
            Self::Spacer { size } => {
                if size.iter().any(|v| !v.is_finite() || *v < 0.0) {
                    return Err("invalid size".into());
                }
            }
            Self::GuestEgui { key, size } => {
                if key.is_empty() || key.len() > 256 {
                    return Err("guest egui key is invalid".into());
                }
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

/// Extension point for host-laid-out UI surfaces.
pub const EP_NOTWIG_UI_SURFACE: ExtensionPoint<dyn UiSurfaceExtension> =
    ExtensionPoint::typed("notwig.ui.surface");

/// Resolved metadata for an embeddable UI surface.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UiSurfaceDescriptor {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub default_size: [f32; 2],
    #[serde(default)]
    pub extension_id: Option<String>,
}

impl UiSurfaceDescriptor {
    pub fn validate(&self) -> Result<(), String> {
        if self.id.is_empty() || self.id.len() > 256 {
            return Err("surface id is invalid".into());
        }
        if self.title.len() > 256 {
            return Err("surface title is too long".into());
        }
        if self.default_size.iter().any(|v| !v.is_finite() || *v < 0.0) {
            return Err("surface default size is invalid".into());
        }
        if let Some(extension_id) = &self.extension_id {
            if extension_id.is_empty() || extension_id.len() > 256 {
                return Err("surface extension id is invalid".into());
            }
        }
        Ok(())
    }
}

/// A host-laid-out extension surface.
///
/// The host creates the `UiHandle` and owns the builder tree. The extension
/// appends operations through `UiHandle`; drawing is performed by the host.
#[notwig_ext_api::notwig_ext_trait]
pub trait UiSurfaceExtension {
    async fn descriptor(&self) -> Result<UiSurfaceDescriptor, ExtensionError>;

    async fn draw(&self, context: UiContext, ui: UiHandle) -> Result<(), ExtensionError>;
}
