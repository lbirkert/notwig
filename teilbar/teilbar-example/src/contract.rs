//! The example's own extension points and contracts.
//!
//! None of these are built into Teilbar. They are exactly what a third-party
//! host would define in its own contract crate.

use teilbar_ext::{
    Cx, ExtensionError, ExtensionPackConfig, UiBuilder, teilbar_ext_point, teilbar_ext_trait,
};

pub const PACK: ExtensionPackConfig =
    ExtensionPackConfig::new("demo.example", "Teilbar Example", "demo");

/// Root application shell.
#[teilbar_ext_point(PACK, App, count = 1)]
pub struct AppPoint;
/// Top bar.
#[teilbar_ext_point(PACK, Header, count = 1)]
pub struct HeaderPoint;
/// Left navigation.
#[teilbar_ext_point(PACK, Sidebar, count = 1)]
pub struct SidebarPoint;
/// Main content.
#[teilbar_ext_point(PACK, Content, count = 1)]
pub struct ContentPoint;
/// Footer status contributions.
#[teilbar_ext_point(PACK, Status, count = 1..)]
pub struct StatusPoint;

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
