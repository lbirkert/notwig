//! The example's own core extension pack.

mod app;
mod content;
mod contract;
mod header;
mod navigation;
mod sidebar;
mod status;
mod style;

pub use app::DemoApp;
pub use content::ContentView;
pub use contract::*;
pub use header::HeaderView;
pub use navigation::NavigationService;
pub use sidebar::SidebarView;
pub use status::{CountStatus, VersionStatus};
