pub use notwig_shell::{CommandRegistry, KeyChord, ShortcutCommand, Shortcuts};

mod bindings;
mod catalog;
mod chord;
mod registry;

#[allow(unused_imports)]
pub use catalog::CommandSpec;
pub use catalog::{COMMANDS, CommandCategory};

#[derive(Debug, Default)]
pub(crate) struct ShortcutEditorState {
    pub(crate) capture: Option<String>,
    pub(crate) filter: String,
}
