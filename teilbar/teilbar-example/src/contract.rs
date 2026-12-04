//! The example's own extension points and contracts.
//!
//! None of these are built into Teilbar. They are exactly what a third-party
//! host would define in its own contract crate.

use teilbar_ext::{Cx, ExtensionError, ExtensionPoint, UiBuilder, teilbar_ext_trait};

/// Root application shell.
pub const EP_APP: ExtensionPoint<dyn AppDispatch> = ExtensionPoint::typed_single("demo.app");
/// Top bar.
pub const EP_HEADER: ExtensionPoint<dyn HeaderDispatch> =
    ExtensionPoint::typed_single("demo.header");
/// Left navigation.
pub const EP_SIDEBAR: ExtensionPoint<dyn SidebarDispatch> =
    ExtensionPoint::typed_single("demo.sidebar");
/// Main content.
pub const EP_CONTENT: ExtensionPoint<dyn ContentDispatch> =
    ExtensionPoint::typed_single("demo.content");
/// Footer status contributions.
pub const EP_STATUS: ExtensionPoint<dyn StatusDispatch> = ExtensionPoint::typed_many("demo.status");

/// Page selected in the sidebar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    /// Welcome page.
    #[default]
    Home,
    /// Extension inventory.
    Extensions,
}

/// Draws the whole application.
#[teilbar_ext_trait]
pub trait App: Send + Sync {
    /// Draws the root builder tree.
    async fn draw(&self, cx: &Cx, ui: UiBuilder) -> Result<UiBuilder, ExtensionError>;
}

/// Draws the top bar.
#[teilbar_ext_trait]
pub trait Header: Send + Sync {
    /// Draws the header region.
    async fn draw(&self, ui: UiBuilder) -> Result<UiBuilder, ExtensionError>;
}

/// Draws the left navigation.
#[teilbar_ext_trait]
pub trait Sidebar: Send + Sync {
    /// Draws the sidebar region.
    async fn draw(&self, ui: UiBuilder) -> Result<UiBuilder, ExtensionError>;
}

/// Draws the main content.
#[teilbar_ext_trait]
pub trait Content: Send + Sync {
    /// Draws the content region.
    async fn draw(&self, ui: UiBuilder) -> Result<UiBuilder, ExtensionError>;
}

/// Contributes one footer status line.
#[teilbar_ext_trait]
pub trait Status: Send + Sync {
    /// Returns the status text.
    async fn text(&self) -> Result<String, ExtensionError>;
}
