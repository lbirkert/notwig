//! The example's own extension points and contracts.
//!
//! None of these are built into Teilbar. They are exactly what a third-party
//! host would define in its own contract crate.

use serde::{Deserialize, Serialize};
use teilbar_ext::{
    ExtensionContext, ExtensionError, ExtensionPackConfig, UiBuilder, teilbar_ext_key,
    teilbar_ext_point, teilbar_ext_trait,
};

pub const PACK: ExtensionPackConfig = ExtensionPackConfig {
    id: "demo.example",
    name: "Teilbar Example",
    author: "demo",
};

/// Page selected in the sidebar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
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
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Draws the top bar.
#[teilbar_ext_trait]
pub trait Header: Send + Sync {
    /// Draws the header region.
    async fn draw(&self, ui: UiBuilder) -> Result<UiBuilder, ExtensionError>;
}

/// Reads and changes the selected page.
#[teilbar_ext_trait]
pub trait Navigation: Send + Sync {
    async fn page(&self) -> Result<Page, ExtensionError>;
    async fn select(&self, page: Page) -> Result<(), ExtensionError>;
}

/// Draws the left navigation.
#[teilbar_ext_trait]
pub trait Sidebar: Send + Sync {
    /// Draws the sidebar region.
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Draws the main content.
#[teilbar_ext_trait]
pub trait Content: Send + Sync {
    /// Draws the content region.
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Contributes one footer status line.
#[teilbar_ext_trait]
pub trait Status: Send + Sync {
    /// Returns the status text.
    async fn text(&self) -> Result<String, ExtensionError>;
}

/// Root application shell.
#[teilbar_ext_point(PACK, App, count = 1)]
pub struct AppEp;
/// Top bar.
#[teilbar_ext_point(PACK, Header, count = 1)]
pub struct HeaderEp;
/// Left navigation.
#[teilbar_ext_point(PACK, Sidebar, count = 1)]
pub struct SidebarEp;
/// Main content.
#[teilbar_ext_point(PACK, Content, count = 1)]
pub struct ContentEp;
/// Shared navigation state.
#[teilbar_ext_point(PACK, Navigation, count = 1)]
pub struct NavigationEp;
/// Footer status contributions, selected by a stable key.
#[teilbar_ext_key(Status)]
pub struct StatusKey<'a>(&'a str);
