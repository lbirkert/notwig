mod bindings;
mod catalog;
mod chord;
mod registry;

pub use bindings::Shortcuts;
pub use chord::KeyChord;
pub use notwig_ext_core::ShortcutCommand;
pub use registry::CommandRegistry;

#[allow(unused_imports)]
pub use catalog::CommandSpec;
pub use catalog::{COMMANDS, CommandCategory};

#[derive(Debug, Default)]
pub(crate) struct ShortcutEditorState {
    pub(crate) capture: Option<String>,
    pub(crate) filter: String,
}
