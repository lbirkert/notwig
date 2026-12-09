//! Example Notwig extension.
//!
//! Implementations live in modules. This crate root only wires exports and
//! keeps lifecycle entrypoints last.

#![allow(clippy::unused_async, clippy::unused_async_trait_impl)]

mod example_panel;
mod humanize;
mod pan;
mod point;

pub use example_panel::{
    EXAMPLE_PANEL_ID, ExampleBottomPanel, OPEN_EXAMPLE_PANEL_COMMAND_ID,
    OpenExamplePanelCommandExtension,
};
pub use humanize::{HUMANIZE_COMMAND_ID, HumanizeCommandExtension};
pub use pan::{PAN_SUB_EDITOR_ID, PanSubEditor};
pub use point::{EXAMPLE_POINT, ExamplePoint};

use notwig_contracts::{
    EP_COMMANDS, EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR, EP_NOTWIG_BOTTOM_PANEL, ExtensionBuilder,
    PreloadBuilder, UnloadContext, notwig_ext,
};

#[notwig_ext(preload)]
pub fn preload(extension: &mut PreloadBuilder) {
    extension.register_extension_point(EXAMPLE_POINT);
}

#[notwig_ext(load)]
pub fn load(extension: &mut ExtensionBuilder) {
    extension
        .register_extension(EP_COMMANDS, HumanizeCommandExtension)
        .expect("matching command trait");
    extension
        .register_extension(EP_COMMANDS, OpenExamplePanelCommandExtension)
        .expect("matching command trait");
    extension
        .register_extension(EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR, PanSubEditor::new())
        .expect("matching sub-editor trait");
    extension
        .register_extension(EP_NOTWIG_BOTTOM_PANEL, ExampleBottomPanel::new())
        .expect("matching bottom-panel trait");
}

#[notwig_ext(unload)]
pub fn unload(_context: &mut UnloadContext) {}
