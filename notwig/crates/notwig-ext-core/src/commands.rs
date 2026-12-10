//! Commands extension definition.

use crate::extensions::{CommandContext, CommandDescriptor, CommandEffect};
use teilbar_ext::ExtensionPack;

/// Commands contributed by extensions and by the built-in catalog.
#[teilbar_ext::teilbar_ext_trait]
pub trait Command {
    async fn descriptor(
        &self,
        cx: &::teilbar_ext::Cx,
    ) -> Result<CommandDescriptor, ::teilbar_ext::ExtensionError>;

    async fn execute(
        &self,
        cx: &::teilbar_ext::Cx,
        context: CommandContext,
    ) -> Result<CommandEffect, ::teilbar_ext::ExtensionError>;
}

/// Stable host point id for commands.
#[teilbar_ext::teilbar_ext_point(PACK, Command, id = "notwig.commands", count = 0..)]
pub struct CommandsEp;

/// Registers the commands point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(CommandsEp);
}
