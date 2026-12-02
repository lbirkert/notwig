//! Guest-owned immediate-mode UI builder.

use std::sync::{Arc, Mutex, OnceLock};

use crate::context::ThemeSnapshot;
use crate::extension_point::ExtensionPoint;
use crate::rpc::ExtensionError;
use egui::emath::{Align, Rect, Vec2};
use egui::{Color32, FontFamily, FontId};
use notwig_ui_layout::{
    Layout, LayoutUi, Padding, PlacedNode, Scene, SizePolicy, Spacing, TextMeasurer, UiFont,
    UiFontFamily, UiNode, UiTextStyle,
};
use serde::{Deserialize, Serialize};

static ENGINE: OnceLock<Mutex<GuestLayoutEngine>> = OnceLock::new();

fn with_engine<R>(f: impl FnOnce(&GuestLayoutEngine) -> R) -> R {
    let engine = ENGINE.get_or_init(|| Mutex::new(GuestLayoutEngine::new()));
    let engine = engine
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    f(&engine)
}

struct GuestLayoutEngine {
    context: egui::Context,
    assets_version: Option<u64>,
}

impl GuestLayoutEngine {
    fn new() -> Self {
        let context = egui::Context::default();
        let _ = context.run(egui::RawInput::default(), |_| {});
        Self {
            context,
            assets_version: None,
        }
    }
}

impl TextMeasurer for GuestLayoutEngine {
    fn measure(&self, text: &str, font: &UiFont, wrap_width: f32) -> Vec2 {
        let family = match &font.family {
            UiFontFamily::Proportional => FontFamily::Proportional,
            UiFontFamily::Monospace => FontFamily::Monospace,
            UiFontFamily::Name(name) => FontFamily::Name(Arc::from(name.as_str())),
        };
        let font_id = FontId::new(font.size, family);
        self.context
            .fonts(|fonts| fonts.layout(text.to_owned(), font_id, Color32::WHITE, wrap_width))
            .size()
    }
}

/// One font asset supplied by the host after extension load.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiFontAsset {
    /// Font name used by the family map.
    pub name: String,
    /// Font bytes.
    pub data: Vec<u8>,
    /// Font collection index.
    #[serde(default)]
    pub index: u32,
}

/// One egui font family mapping.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiFontFamilyAsset {
    /// Family name, such as `Proportional` or `Monospace`.
    pub name: String,
    /// Ordered font names.
    pub fonts: Vec<String>,
}

/// Host assets cached by the guest layout engine.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UiAssets {
    /// Asset version; redundant updates with the same version are ignored.
    pub version: u64,
    /// Host display scale.
    pub pixels_per_point: f32,
    /// Host theme colors.
    pub theme: ThemeSnapshot,
    /// Host font data.
    #[serde(default)]
    pub fonts: Vec<UiFontAsset>,
    /// Host font family mappings.
    #[serde(default)]
    pub families: Vec<UiFontFamilyAsset>,
}

impl GuestLayoutEngine {
    fn update_assets(&mut self, assets: &UiAssets) {
        if self.assets_version == Some(assets.version) {
            return;
        }
        let mut definitions = egui::FontDefinitions::default();
        for font in &assets.fonts {
            definitions.font_data.insert(
                font.name.clone(),
                egui::FontData::from_owned(font.data.clone()).into(),
            );
        }
        if !assets.families.is_empty() {
            definitions.families.clear();
            for family in &assets.families {
                let family_name = match family.name.as_str() {
                    "Monospace" => FontFamily::Monospace,
                    "Proportional" => FontFamily::Proportional,
                    name => FontFamily::Name(Arc::from(name)),
                };
                definitions
                    .families
                    .insert(family_name, family.fonts.clone());
            }
        }
        self.context.set_fonts(definitions);
        self.context.set_pixels_per_point(assets.pixels_per_point);
        self.assets_version = Some(assets.version);
    }
}

/// Updates the guest layout engine with host font/theme assets.
pub fn update_assets(assets: UiAssets) {
    let engine = ENGINE.get_or_init(|| Mutex::new(GuestLayoutEngine::new()));
    let mut engine = engine
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    engine.update_assets(&assets);
}

/// Decodes and applies one `update_assets` ABI payload.
pub fn update_assets_bytes(bytes: &[u8]) -> Result<(), ExtensionError> {
    let assets = bitcode::deserialize::<UiAssets>(bytes)
        .map_err(|error| ExtensionError::new(format!("decode UI assets: {error}")))?;
    update_assets(assets);
    Ok(())
}

/// An owned guest UI builder.
///
/// A builder is created by the parent for a child draw, moved to the child, and
/// returned. `child()` seeds a child frame; `add()` merges a returned child at
/// the current cursor and advances the parent by the child's size.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UiBuilder {
    nodes: Vec<UiNode>,
    layout: LayoutUi,
    clip_rect: Rect,
    id: u64,
    container: ContainerKind,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
enum ContainerKind {
    #[default]
    None,
    Column {
        gap: f32,
        padding: Padding,
    },
    Row {
        gap: f32,
        padding: Padding,
    },
    Stack {
        padding: Padding,
    },
}

impl ContainerKind {
    fn padding(self) -> Padding {
        match self {
            Self::None => Padding::ZERO,
            Self::Column { padding, .. } | Self::Row { padding, .. } | Self::Stack { padding } => {
                padding
            }
        }
    }
}

impl UiBuilder {
    /// Creates a root builder using the default vertical layout.
    #[must_use]
    pub fn new(max_rect: Rect) -> Self {
        Self::with_layout(max_rect, Layout::top_down(Align::LEFT), Spacing::default())
    }

    /// Creates a builder with an explicit layout and spacing.
    #[must_use]
    pub fn with_layout(max_rect: Rect, layout: Layout, spacing: Spacing) -> Self {
        Self {
            nodes: Vec::new(),
            layout: LayoutUi::new(max_rect, layout, spacing),
            clip_rect: max_rect,
            id: 0,
            container: ContainerKind::None,
        }
    }

    /// Creates a constrained child builder at the parent's current layout point.
    #[must_use]
    pub fn child(&self) -> Self {
        let max_rect = self.layout.available_rect_before_wrap();
        Self {
            nodes: Vec::new(),
            layout: LayoutUi::new(max_rect, *self.layout.layout(), self.layout.spacing()),
            clip_rect: self.clip_rect.intersect(max_rect),
            id: self.id.wrapping_add(1),
            container: ContainerKind::None,
        }
    }

    /// Merges a child builder into this builder and advances the parent cursor.
    pub fn add(&mut self, child: Self) {
        let (node, size) = child.finish_with_size();
        self.add_node(node, size);
    }

    /// Creates a column child builder at the current layout point.
    #[must_use]
    pub fn column(&self, gap: f32, padding: Padding) -> Self {
        self.container_builder(
            Layout::top_down(Align::LEFT),
            Spacing::new(Vec2::new(0.0, gap)),
            ContainerKind::Column { gap, padding },
        )
    }

    /// Creates a row child builder at the current layout point.
    #[must_use]
    pub fn row(&self, gap: f32, padding: Padding) -> Self {
        self.container_builder(
            Layout::left_to_right(Align::TOP),
            Spacing::new(Vec2::new(gap, 0.0)),
            ContainerKind::Row { gap, padding },
        )
    }

    /// Creates a stack child builder at the current layout point.
    #[must_use]
    pub fn stack(&self, padding: Padding) -> Self {
        self.container_builder(
            Layout::top_down(Align::LEFT),
            Spacing::default(),
            ContainerKind::Stack { padding },
        )
    }

    fn container_builder(
        &self,
        layout: Layout,
        spacing: Spacing,
        container: ContainerKind,
    ) -> Self {
        let max_rect = self.layout.available_rect_before_wrap();
        Self {
            nodes: Vec::new(),
            layout: LayoutUi::new(max_rect, layout, spacing),
            clip_rect: self.clip_rect.intersect(max_rect),
            id: self.id.wrapping_add(1),
            container,
        }
    }

    /// Returns the current layout rectangle for this builder.
    #[must_use]
    pub fn min_rect(&self) -> Rect {
        self.layout.min_rect()
    }

    /// Returns the output size, including container padding.
    #[must_use]
    pub fn size(&self) -> Vec2 {
        self.min_rect().size() + self.container.padding().size()
    }

    /// Adds a label with the default text style.
    pub fn label(&mut self, text: impl Into<String>) {
        self.label_with_style(text, UiTextStyle::default());
    }

    /// Adds a label with an explicit text style.
    pub fn label_with_style(&mut self, text: impl Into<String>, style: UiTextStyle) {
        self.push(UiNode::label_with_style(text, style));
    }

    /// Adds a button with the default text style.
    pub fn button(&mut self, id: impl Into<String>, text: impl Into<String>) {
        self.button_with_style(id, text, UiTextStyle::default(), true);
    }

    /// Adds a button with an explicit text style.
    pub fn button_with_style(
        &mut self,
        id: impl Into<String>,
        text: impl Into<String>,
        style: UiTextStyle,
        enabled: bool,
    ) {
        self.push(UiNode::button_with_style(id, text, style, enabled));
    }

    /// Adds a separator spanning the current available width.
    pub fn separator(&mut self) {
        self.push(UiNode::separator());
    }

    /// Adds fixed empty space.
    pub fn spacer(&mut self, size: Vec2) {
        self.push(UiNode::spacer(size));
    }

    /// Adds a guest-egui leaf with a stable key and fixed size.
    pub fn guest_egui(&mut self, key: impl Into<String>, size: Vec2) {
        self.push(UiNode::guest_egui(key, size));
    }

    /// Finishes the builder as a renderer node.
    #[must_use]
    pub fn finish(self) -> UiNode {
        self.finish_with_size().0
    }

    /// Lays out this builder into a placed scene.
    #[must_use]
    pub fn scene(self, available: Vec2) -> Scene {
        let (node, _) = self.finish_with_size();
        with_engine(|engine| Scene::layout(&node, available, engine))
    }

    fn finish_with_size(self) -> (UiNode, Vec2) {
        let content_size = self.min_rect().size();
        let size = content_size + self.container.padding().size();
        let mut nodes = self.nodes;
        let node = match self.container {
            ContainerKind::None => match nodes.len() {
                0 => UiNode::spacer(Vec2::ZERO),
                1 => nodes.remove(0),
                _ => UiNode::column(nodes),
            },
            ContainerKind::Column { gap, padding } => {
                UiNode::column(nodes).with_gap(gap).with_padding(padding)
            }
            ContainerKind::Row { gap, padding } => {
                UiNode::row(nodes).with_gap(gap).with_padding(padding)
            }
            ContainerKind::Stack { padding } => UiNode::stack(nodes).with_padding(padding),
        };
        (node.with_size(SizePolicy::fixed(size)), size)
    }

    fn push(&mut self, node: UiNode) {
        let available = self.layout.available_size_before_wrap();
        let size = with_engine(|engine| node.measure_with(engine, available));
        self.add_node(node, size);
    }

    fn add_node(&mut self, node: UiNode, size: Vec2) {
        let rect = Rect::from_min_size(self.layout.next_widget_position(), size);
        self.layout.advance_cursor_after_rect(rect);
        self.nodes.push(node.with_size(SizePolicy::fixed(size)));
    }
}

impl UiBuilder {
    /// Returns the placed root for tests and host adapters.
    #[must_use]
    pub fn placed(self, available: Vec2) -> PlacedNode {
        self.scene(available).root
    }
}

/// Root application UI contract.
pub const EP_NOTWIG_APP: ExtensionPoint<dyn AppExtension> =
    ExtensionPoint::typed_single("notwig.app");

/// The root application shell draw contract.
///
/// The host creates the initial builder and invokes only this draw. The shell
/// recursively calls other extensions' named draw methods.
#[notwig_ext_api::notwig_ext_trait]
pub trait AppExtension {
    async fn draw(&self, ui: UiBuilder) -> Result<UiBuilder, ExtensionError>;
}
