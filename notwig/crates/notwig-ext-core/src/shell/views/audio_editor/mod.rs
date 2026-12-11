//! Builder audio editor state, geometry, model, and region.

pub(crate) mod geometry;
pub(crate) mod model;
pub(crate) mod panel;
pub(crate) mod region;
pub(crate) mod state;

pub use model::ClipLane;
pub use state::{AudioSubEditor, ClipEditorState};
