//! Commands extension definition.

use crate::PACK;
use crate::extensions::{CommandContext, CommandDescriptor, CommandEffect};
use teilbar::prelude::*;

/// Commands contributed by extensions and by the built-in catalog.
#[teilbar_ext_trait]
pub trait Command {
    async fn descriptor(&self, cx: &ExtensionContext) -> Result<CommandDescriptor, ExtensionError>;

    async fn execute(
        &self,
        cx: &ExtensionContext,
        context: CommandContext,
    ) -> Result<CommandEffect, ExtensionError>;
}

/// Stable host point id for commands.
#[teilbar_ext_point(PACK, Command, count = 0..)]
pub struct CommandsEp;

/// Registers the commands point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(CommandsEp);
}
