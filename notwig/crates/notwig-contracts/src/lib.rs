//! Notwig domain contracts expressed as Teilbar extension points.
//!
//! These traits live here rather than in Teilbar because their payloads are
//! Notwig domain types. The runtime, loader, scheduler, and wire protocol all
//! come from `teilbar-ext`.

use notwig_core::extension_command::{CommandContext, CommandDescriptor, CommandEffect};
use teilbar_ext::{Cx, ExtensionError, ExtensionPackConfig};
use teilbar_ext::{teilbar_ext_point, teilbar_ext_trait};

pub use notwig_core::extension_command;
pub use teilbar_ext;

/// Core owner identity. Core registrations use the same point ids as packages.
pub const PACK: ExtensionPackConfig = ExtensionPackConfig {
    id: "notwig.core",
    name: "Notwig Core",
    author: "notwig",
};

/// Commands contributed by extensions and by the built-in catalog.
#[teilbar_ext_trait]
pub trait Command {
    async fn descriptor(&self, cx: &Cx) -> Result<CommandDescriptor, ExtensionError>;

    async fn execute(
        &self,
        cx: &Cx,
        context: CommandContext,
    ) -> Result<CommandEffect, ExtensionError>;
}

/// Stable host point id for commands, preserved from the previous system.
#[teilbar_ext_point(PACK, Command, id = "notwig.commands", count = 0..)]
pub struct CommandsEp;
