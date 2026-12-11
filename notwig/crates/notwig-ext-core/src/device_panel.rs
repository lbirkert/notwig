//! Device panel extension definition.

use crate::PACK;
use teilbar::prelude::*;

/// Extension-drawn device panel keyed by device type id.
#[teilbar_ext_trait]
pub trait DevicePanel {
    async fn descriptor(&self, cx: &ExtensionContext) -> Result<String, ExtensionError>;

    async fn draw(
        &self,
        cx: &ExtensionContext,
        context: crate::extensions::DeviceDrawContext,
    ) -> Result<notwig_ext_core::PanelFrame, ExtensionError>;
}

/// Host point id for device panels.
#[teilbar_ext_point(PACK, DevicePanel, count = 0..)]
pub struct DevicePanelEp;

/// Registers the device panel point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(DevicePanelEp);
}

pub mod context {
    use std::collections::BTreeMap;

    use notwig_core::{ParamId, ParamValue};
    use serde::{Deserialize, Serialize};

    use crate::device_panel::geometry::Color;
    use crate::device_panel::panel_frame::PanelInput;

    /// Host theme colors copied into the guest for one panel frame.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    pub struct ThemeSnapshot {
        /// Primary accent color.
        pub accent: Color,
        /// Dimmed accent for inactive highlights.
        pub accent_dim: Color,
        /// Playhead and transport marker.
        pub playhead: Color,
        /// Base panel background.
        pub panel: Color,
        /// Raised panel and widget background.
        pub panel_light: Color,
        /// Timeline lane background.
        pub lane: Color,
        /// Primary grid line.
        pub grid: Color,
        /// Emphasized grid line and hover background.
        pub grid_strong: Color,
        /// Primary text.
        pub text: Color,
        /// Secondary and disabled text.
        pub text_muted: Color,
        /// Selection fill.
        pub selection: Color,
        /// Audio clip fill.
        pub clip_audio: Color,
        /// MIDI clip fill.
        pub clip_midi: Color,
    }

    impl Default for ThemeSnapshot {
        fn default() -> Self {
            Self {
                accent: Color::rgb(255, 166, 66),
                accent_dim: Color::rgb(138, 86, 32),
                playhead: Color::rgb(255, 110, 90),
                panel: Color::rgb(23, 24, 29),
                panel_light: Color::rgb(31, 33, 39),
                lane: Color::rgb(27, 29, 35),
                grid: Color::rgb(44, 47, 56),
                grid_strong: Color::rgb(62, 66, 78),
                text: Color::rgb(235, 237, 242),
                text_muted: Color::rgb(148, 153, 166),
                selection: Color::rgb(255, 210, 120),
                clip_audio: Color::rgb(62, 142, 189),
                clip_midi: Color::rgb(126, 170, 96),
            }
        }
    }

    /// Input and output peaks measured for one device during the latest block.
    #[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
    pub struct DeviceMeterSnapshot {
        /// Left-channel peak before the device.
        pub input_peak_l: f32,
        /// Right-channel peak before the device.
        pub input_peak_r: f32,
        /// Left-channel peak after the device.
        pub output_peak_l: f32,
        /// Right-channel peak after the device.
        pub output_peak_r: f32,
    }

    /// Everything the host supplies for one device panel frame.
    ///
    /// The guest receives this serialized before it draws and must not retain it
    /// beyond the draw call. Cache per-instance UI state on the device, keyed by
    /// [`device_id`](Self::device_id).
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    pub struct DeviceDrawContext {
        /// Stable identity of this device instance.
        pub device_id: String,
        /// Device type id.
        pub type_id: String,
        /// User-facing device name.
        pub name: String,
        /// Engine sample rate.
        pub sample_rate: u32,
        /// Panel width in points.
        pub width: f32,
        /// Panel height in points.
        pub height: f32,
        /// Whether the device is selected.
        pub selected: bool,
        /// Whether the device is bypassed.
        pub bypassed: bool,
        /// Current parameter values by id.
        pub params: BTreeMap<ParamId, ParamValue>,
        /// Active host theme.
        pub theme: ThemeSnapshot,
        /// Pointer, keyboard, and focus snapshot for the panel path.
        #[serde(default)]
        pub input: PanelInput,
        /// Latest input/output peaks measured by the engine.
        #[serde(default)]
        pub meter: DeviceMeterSnapshot,
    }
}

pub mod cursor {
    use serde::{Deserialize, Serialize};

    /// A neutral cursor request for extension panels.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
    pub enum CursorIcon {
        /// The platform default cursor.
        #[default]
        Default,
        /// A pointing hand, for clickable controls.
        PointingHand,
        /// Vertical resize, for vertical drag controls.
        ResizeVertical,
        /// Horizontal resize, for horizontal drag controls.
        ResizeHorizontal,
        /// Text input cursor.
        Text,
        /// Open-hand grab.
        Grab,
        /// Closed-hand grabbing.
        Grabbing,
    }
}

pub mod geometry {
    use serde::{Deserialize, Serialize};

    /// A renderer-neutral RGBA color.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    pub struct Color {
        /// Red channel.
        pub r: u8,
        /// Green channel.
        pub g: u8,
        /// Blue channel.
        pub b: u8,
        /// Alpha channel.
        pub a: u8,
    }

    impl Color {
        /// Fully transparent black.
        pub const TRANSPARENT: Self = Self::rgba(0, 0, 0, 0);
        /// Opaque black.
        pub const BLACK: Self = Self::rgba(0, 0, 0, 255);
        /// Opaque white.
        pub const WHITE: Self = Self::rgba(255, 255, 255, 255);

        /// Builds an opaque RGB color.
        #[must_use]
        pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
            Self::rgba(r, g, b, 255)
        }

        /// Builds an RGBA color with the given alpha.
        #[must_use]
        pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
            Self { r, g, b, a }
        }
    }

    impl Default for Color {
        fn default() -> Self {
            Self::TRANSPARENT
        }
    }
}

pub mod panel {
    use notwig_core::{ParamId, ParamValue};
    use serde::{Deserialize, Serialize};

    use crate::device_panel::context::DeviceDrawContext;
    use crate::device_panel::cursor::CursorIcon;
    use crate::device_panel::panel_frame::PanelFrame;

    /// A host-side action requested by an extension panel.
    ///
    /// Actions are validated against the device spec before the host applies them.
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    pub enum PanelAction {
        /// Set a parameter using its normalized `0..=1` value.
        SetParamNormalized {
            /// Parameter to change.
            param_id: ParamId,
            /// Normalized value, clamped by the host.
            norm: f32,
        },
        /// Set a parameter to an exact value.
        SetParamValue {
            /// Parameter to change.
            param_id: ParamId,
            /// Exact value, validated against the parameter kind and range.
            value: ParamValue,
        },
        /// Request a cursor icon for the panel surface.
        SetCursor {
            /// Requested cursor.
            cursor: CursorIcon,
        },
        /// Request another UI frame.
        RequestRepaint,
    }

    /// Host-side sink for extension device panels.
    ///
    /// Implementations should key retained UI state by
    /// [`DeviceDrawContext::device_id`], not by device type. The context carries
    /// per-frame input snapshots and theme.
    pub trait DevicePanelHost {
        /// Draws the egui panel for one device instance.
        fn draw_device_panel(
            &mut self,
            type_id: &str,
            context: &DeviceDrawContext,
        ) -> Option<PanelFrame>;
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
                if let ParamValue::F64(value) = value {
                    if !value.is_finite() {
                        return Err("parameter value is not finite");
                    }
                }
                Ok(())
            }
            PanelAction::SetCursor { .. } | PanelAction::RequestRepaint => Ok(()),
        }
    }
}

pub mod panel_frame {
    //! Guest-owned extension panels.
    //!
    //! The wire types in this module are deliberately independent of `egui`'s
    //! internal serialization format. Extensions run a private `egui::Context` and
    //! send only tessellated meshes, texture deltas, and validated host actions.
    //! The host decodes those bytes, remaps texture ids, and composites the meshes.

    use serde::{Deserialize, Serialize};

    use crate::device_panel::cursor::CursorIcon;
    use crate::device_panel::panel::{PanelAction, validate_action};

    /// Maximum serialized size of one panel frame.
    pub const MAX_PANEL_FRAME_BYTES: usize = 8 * 1024 * 1024;
    /// Maximum number of meshes in one frame.
    pub const MAX_PANEL_MESHES: usize = 8 * 1024;
    /// Maximum number of vertices across all meshes in one frame.
    pub const MAX_PANEL_VERTICES: usize = 262_144;
    /// Maximum number of indices across all meshes in one frame.
    pub const MAX_PANEL_INDICES: usize = 786_432;
    /// Maximum number of texture deltas in one frame.
    pub const MAX_PANEL_TEXTURES: usize = 256;
    /// Maximum width or height of one texture.
    pub const MAX_PANEL_TEXTURE_DIM: u32 = 8 * 1024;
    /// Maximum total texels uploaded in one frame.
    pub const MAX_PANEL_TEXTURE_TEXELS: usize = 16 * 1024 * 1024;
    /// Maximum number of input events in one frame.
    pub const MAX_PANEL_EVENTS: usize = 2 * 1024;
    /// Maximum size of one text event or copied string.
    pub const MAX_PANEL_TEXT_BYTES: usize = 64 * 1024;
    /// Maximum number of host actions in one frame.
    pub const MAX_PANEL_ACTIONS: usize = 256;

    /// Keyboard modifier state included with panel input events.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
    pub struct PanelModifiers {
        /// Alt/Option held.
        pub alt: bool,
        /// Control held.
        pub ctrl: bool,
        /// Shift held.
        pub shift: bool,
        /// macOS Command held.
        pub mac_cmd: bool,
        /// Platform command modifier held.
        pub command: bool,
    }

    /// Pointer button used by a [`PanelEvent::PointerButton`] event.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    pub enum PanelPointerButton {
        /// Primary button.
        Primary,
        /// Secondary button.
        Secondary,
        /// Middle button.
        Middle,
    }

    /// Serializable pointer, keyboard, and IME input for one panel frame.
    #[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
    pub struct PanelInput {
        /// Panel width in points.
        pub width: f32,
        /// Panel height in points.
        pub height: f32,
        /// Physical pixels per logical point.
        pub pixels_per_point: f32,
        /// Frame time in seconds, if the host has one.
        pub time: Option<f64>,
        /// Whether the panel window currently has focus.
        pub focused: bool,
        /// Maximum texture dimension the host can upload, in texels.
        pub max_texture_side: u32,
        /// Modifier state at the start of the frame.
        pub modifiers: PanelModifiers,
        /// Input events in delivery order.
        pub events: Vec<PanelEvent>,
    }

    impl PanelInput {
        /// Validates geometry, scale, texture limits, and event counts.
        ///
        /// Rejects non-finite or non-positive size/scale values, a zero or oversized
        /// texture side, more than [`MAX_PANEL_EVENTS`] events, and malformed
        /// individual events.
        pub fn validate(&self) -> Result<(), PanelFrameError> {
            if !self.width.is_finite()
                || !self.height.is_finite()
                || self.width <= 0.0
                || self.height <= 0.0
            {
                return Err(PanelFrameError::InvalidInput("panel size"));
            }
            if !self.pixels_per_point.is_finite() || self.pixels_per_point <= 0.0 {
                return Err(PanelFrameError::InvalidInput("pixels-per-point"));
            }
            if self.time.is_some_and(|time| !time.is_finite()) {
                return Err(PanelFrameError::InvalidInput("time"));
            }
            if self.max_texture_side == 0 || self.max_texture_side > MAX_PANEL_TEXTURE_DIM {
                return Err(PanelFrameError::InvalidInput("max texture side"));
            }
            if self.events.len() > MAX_PANEL_EVENTS {
                return Err(PanelFrameError::TooManyEvents {
                    limit: MAX_PANEL_EVENTS,
                });
            }
            for event in &self.events {
                event.validate()?;
            }
            Ok(())
        }
    }

    /// One serializable input event delivered to a guest panel.
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    pub enum PanelEvent {
        /// Pointer moved to a panel-space position.
        PointerMoved {
            /// Position in points.
            pos: [f32; 2],
        },
        /// A pointer button changed state.
        PointerButton {
            /// Position in points.
            pos: [f32; 2],
            /// Button that changed.
            button: PanelPointerButton,
            /// Whether the button is now pressed.
            pressed: bool,
            /// Modifier state at the event.
            modifiers: PanelModifiers,
        },
        /// The pointer left the panel.
        PointerGone,
        /// Mouse-wheel or trackpad scroll.
        MouseWheel {
            /// Scroll delta in points.
            delta: [f32; 2],
            /// Modifier state at the event.
            modifiers: PanelModifiers,
        },
        /// A key changed state.
        Key {
            /// egui key name; at most 64 bytes.
            key: String,
            /// Whether the key is now pressed.
            pressed: bool,
            /// Whether this is an auto-repeat.
            repeat: bool,
            /// Modifier state at the event.
            modifiers: PanelModifiers,
        },
        /// Text input produced by the platform.
        Text(String),
        /// Copy was requested.
        Copy,
        /// Cut was requested.
        Cut,
        /// Clipboard text was pasted.
        Paste(String),
        /// The window focus state changed.
        WindowFocused(bool),
    }

    impl PanelEvent {
        fn validate(&self) -> Result<(), PanelFrameError> {
            match self {
                Self::PointerMoved { pos } | Self::PointerButton { pos, .. } => {
                    if !finite_pair(*pos) {
                        return Err(PanelFrameError::InvalidInput("pointer"));
                    }
                }
                Self::MouseWheel { delta, .. } => {
                    if !finite_pair(*delta) {
                        return Err(PanelFrameError::InvalidInput("scroll"));
                    }
                }
                Self::Key { key, .. } => {
                    if key.len() > 64 {
                        return Err(PanelFrameError::InvalidInput("key name"));
                    }
                }
                Self::Text(text) | Self::Paste(text) => {
                    if text.len() > MAX_PANEL_TEXT_BYTES {
                        return Err(PanelFrameError::TextTooLong {
                            limit: MAX_PANEL_TEXT_BYTES,
                        });
                    }
                }
                Self::PointerGone | Self::Copy | Self::Cut | Self::WindowFocused(_) => {}
            }
            Ok(())
        }
    }

    /// One tessellated mesh and its guest clip rectangle.
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    pub struct PanelPrimitive {
        /// Clip rectangle in panel points as `[min_x, min_y, max_x, max_y]`.
        pub clip_rect: [f32; 4],
        /// Mesh to composite inside the clip rectangle.
        pub mesh: PanelMesh,
    }

    /// One tessellated mesh.
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    pub struct PanelMesh {
        /// Triangle indices; length must be a multiple of three and each index must
        /// reference a vertex in this mesh.
        pub indices: Vec<u32>,
        /// Mesh vertices.
        pub vertices: Vec<PanelVertex>,
        /// Guest-managed egui texture id that the host remaps.
        pub texture_id: u64,
    }

    /// One mesh vertex in panel space.
    #[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
    pub struct PanelVertex {
        /// Position in points; must be finite.
        pub pos: [f32; 2],
        /// Normalized texture coordinates; must be finite.
        pub uv: [f32; 2],
        /// Premultiplied sRGBA color.
        pub color: [u8; 4],
    }

    /// Texture filtering and wrapping requested by the guest.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
    pub struct PanelTextureOptions {
        /// Use linear filtering instead of nearest.
        pub linear: bool,
        /// Repeat addressing instead of clamping.
        pub repeat: bool,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct PanelImage {
        /// Image width in texels.
        pub width: u32,
        /// Image height in texels.
        pub height: u32,
        /// Premultiplied sRGBA pixels packed as little-endian `u32`.
        pub pixels: Vec<u32>,
    }

    impl PanelImage {
        /// Returns `width * height`, or `usize::MAX` on overflow.
        #[must_use]
        pub fn texels(&self) -> usize {
            usize::try_from(self.width)
                .ok()
                .and_then(|width| {
                    usize::try_from(self.height)
                        .ok()
                        .and_then(|height| width.checked_mul(height))
                })
                .unwrap_or(usize::MAX)
        }
    }

    /// A full or partial texture upload for one guest texture id.
    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct PanelTextureDelta {
        /// Guest-managed egui texture id.
        pub id: u64,
        /// Patch origin for a partial upload, or `None` for a full upload.
        pub pos: Option<[u32; 2]>,
        /// Filtering and wrapping options.
        pub options: PanelTextureOptions,
        /// Pixel data; `pixels.len()` must equal `width * height`.
        pub image: PanelImage,
    }

    /// One validated guest panel frame.
    #[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
    pub struct PanelFrame {
        /// Tessellated meshes to composite.
        pub primitives: Vec<PanelPrimitive>,
        /// Texture uploads and patches.
        pub textures: Vec<PanelTextureDelta>,
        /// Guest texture ids the host should release.
        pub free_textures: Vec<u64>,
        /// Host actions requested by the guest.
        pub actions: Vec<PanelAction>,
        /// Requested cursor icon.
        pub cursor: Option<CursorIcon>,
        /// Whether the guest wants keyboard focus.
        pub wants_keyboard: bool,
        /// Whether the guest wants pointer input.
        pub wants_pointer: bool,
        /// Text the guest placed on the platform clipboard.
        pub copy_text: Option<String>,
        /// Requested delay before the next frame, in milliseconds.
        pub repaint_after_ms: Option<u32>,
    }

    impl PanelFrame {
        /// Validates all frame counts, bounds, geometry, textures, and actions.
        ///
        /// Enforces the `MAX_PANEL_*` limits, finite vertex and clip coordinates,
        /// triangle index ranges, texture dimensions and pixel counts, the total
        /// texel budget, and finite parameter actions. The host rejects frames that
        /// fail validation.
        pub fn validate(&self) -> Result<(), PanelFrameError> {
            if self.primitives.len() > MAX_PANEL_MESHES {
                return Err(PanelFrameError::TooManyMeshes {
                    limit: MAX_PANEL_MESHES,
                });
            }
            if self.textures.len() > MAX_PANEL_TEXTURES {
                return Err(PanelFrameError::TooManyTextures {
                    limit: MAX_PANEL_TEXTURES,
                });
            }
            if self.actions.len() > MAX_PANEL_ACTIONS {
                return Err(PanelFrameError::TooManyActions {
                    limit: MAX_PANEL_ACTIONS,
                });
            }
            if let Some(text) = &self.copy_text {
                if text.len() > MAX_PANEL_TEXT_BYTES {
                    return Err(PanelFrameError::TextTooLong {
                        limit: MAX_PANEL_TEXT_BYTES,
                    });
                }
            }

            let mut vertices = 0usize;
            let mut indices = 0usize;
            for (index, primitive) in self.primitives.iter().enumerate() {
                validate_clip(primitive.clip_rect, index)?;
                primitive.mesh.validate(index)?;
                vertices = vertices.saturating_add(primitive.mesh.vertices.len());
                indices = indices.saturating_add(primitive.mesh.indices.len());
            }
            if vertices > MAX_PANEL_VERTICES {
                return Err(PanelFrameError::TooManyVertices {
                    limit: MAX_PANEL_VERTICES,
                });
            }
            if indices > MAX_PANEL_INDICES {
                return Err(PanelFrameError::TooManyIndices {
                    limit: MAX_PANEL_INDICES,
                });
            }

            let mut texels = 0usize;
            for (index, texture) in self.textures.iter().enumerate() {
                if texture.image.width == 0
                    || texture.image.height == 0
                    || texture.image.width > MAX_PANEL_TEXTURE_DIM
                    || texture.image.height > MAX_PANEL_TEXTURE_DIM
                {
                    return Err(PanelFrameError::InvalidTexture {
                        index,
                        reason: "dimensions",
                    });
                }
                let size = texture.image.texels();
                if size == usize::MAX || size != texture.image.pixels.len() {
                    return Err(PanelFrameError::InvalidTexture {
                        index,
                        reason: "pixel count",
                    });
                }
                if let Some(pos) = texture.pos {
                    let overflow = pos[0] > texture.image.width || pos[1] > texture.image.height;
                    if overflow {
                        return Err(PanelFrameError::InvalidTexture {
                            index,
                            reason: "patch position",
                        });
                    }
                }
                texels = texels.saturating_add(size);
            }
            if texels > MAX_PANEL_TEXTURE_TEXELS {
                return Err(PanelFrameError::TextureBudget {
                    limit: MAX_PANEL_TEXTURE_TEXELS,
                });
            }

            for (index, action) in self.actions.iter().enumerate() {
                validate_action(action).map_err(|_| PanelFrameError::InvalidAction { index })?;
            }
            Ok(())
        }
    }

    impl PanelMesh {
        fn validate(&self, index: usize) -> Result<(), PanelFrameError> {
            if self.vertices.len() > MAX_PANEL_VERTICES {
                return Err(PanelFrameError::TooManyVertices {
                    limit: MAX_PANEL_VERTICES,
                });
            }
            if self.indices.len() > MAX_PANEL_INDICES {
                return Err(PanelFrameError::TooManyIndices {
                    limit: MAX_PANEL_INDICES,
                });
            }
            if self.indices.len() % 3 != 0 {
                return Err(PanelFrameError::InvalidMesh {
                    index,
                    reason: "index count",
                });
            }
            for vertex in &self.vertices {
                if !finite_pair(vertex.pos) || !finite_pair(vertex.uv) {
                    return Err(PanelFrameError::InvalidMesh {
                        index,
                        reason: "non-finite vertex",
                    });
                }
            }
            for &vertex_index in &self.indices {
                if usize::try_from(vertex_index)
                    .map_or(true, |vertex_index| vertex_index >= self.vertices.len())
                {
                    return Err(PanelFrameError::InvalidMesh {
                        index,
                        reason: "index out of range",
                    });
                }
            }
            Ok(())
        }
    }

    fn validate_clip(clip: [f32; 4], index: usize) -> Result<(), PanelFrameError> {
        if !clip.into_iter().all(f32::is_finite) {
            return Err(PanelFrameError::InvalidMesh {
                index,
                reason: "non-finite clip",
            });
        }
        if clip[0] > clip[2] || clip[1] > clip[3] {
            return Err(PanelFrameError::InvalidMesh {
                index,
                reason: "inverted clip",
            });
        }
        Ok(())
    }

    fn finite_pair(value: [f32; 2]) -> bool {
        value.into_iter().all(f32::is_finite)
    }

    /// Validation failure for panel input, a panel frame, or its actions.
    #[derive(Debug, thiserror::Error, Clone, PartialEq, Eq)]
    pub enum PanelFrameError {
        /// An input field such as size, scale, or event data is invalid.
        #[error("invalid panel input: {0}")]
        InvalidInput(&'static str),
        /// More meshes than [`MAX_PANEL_MESHES`].
        #[error("panel frame exceeds {limit} meshes")]
        TooManyMeshes { limit: usize },
        /// More vertices than [`MAX_PANEL_VERTICES`].
        #[error("panel frame exceeds {limit} vertices")]
        TooManyVertices { limit: usize },
        /// More indices than [`MAX_PANEL_INDICES`].
        #[error("panel frame exceeds {limit} indices")]
        TooManyIndices { limit: usize },
        /// More texture deltas than [`MAX_PANEL_TEXTURES`].
        #[error("panel frame exceeds {limit} textures")]
        TooManyTextures { limit: usize },
        /// More texels uploaded than [`MAX_PANEL_TEXTURE_TEXELS`].
        #[error("panel frame exceeds {limit} texture texels")]
        TextureBudget { limit: usize },
        /// More input events than [`MAX_PANEL_EVENTS`].
        #[error("panel frame exceeds {limit} events")]
        TooManyEvents { limit: usize },
        /// More host actions than [`MAX_PANEL_ACTIONS`].
        #[error("panel frame exceeds {limit} actions")]
        TooManyActions { limit: usize },
        /// Text or a copied string exceeds [`MAX_PANEL_TEXT_BYTES`].
        #[error("panel text exceeds {limit} bytes")]
        TextTooLong { limit: usize },
        /// The mesh at `index` has an invalid index count, non-finite vertex, or
        /// out-of-range vertex index.
        #[error("mesh {index} is invalid: {reason}")]
        InvalidMesh { index: usize, reason: &'static str },
        /// The texture at `index` has invalid dimensions, pixel count, or patch
        /// position.
        #[error("texture {index} is invalid: {reason}")]
        InvalidTexture { index: usize, reason: &'static str },
        /// The action at `index` contains a non-finite parameter value.
        #[error("action {index} is invalid")]
        InvalidAction { index: usize },
    }
}

pub use context::*;
pub use cursor::*;
pub use geometry::*;
pub use panel::*;
pub use panel_frame::*;
