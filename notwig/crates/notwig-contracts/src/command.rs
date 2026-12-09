//! Versioned command contribution contract.

pub use notwig_core::extension_command::*;

use crate::extension_point::ExtensionPoint;
use crate::rpc::ExtensionError;

/// Built-in extension point for command implementations.
pub const EP_COMMANDS: ExtensionPoint<dyn CommandExtension> =
    ExtensionPoint::typed("notwig.commands");

/// Command extension interface registered on [`EP_COMMANDS`].
///
/// Implementations use `#[notwig_ext_impl(CommandExtension)]` on an inherent impl block.
/// The host owns validation, lowering, selection, and undo; commands only read
/// a bounded [`CommandContext`] and return a [`CommandEffect`].
#[notwig_ext_api::notwig_ext_trait]
pub trait CommandExtension {
    /// Returns the command metadata used in the palette and shortcut editor.
    async fn descriptor(&self) -> Result<CommandDescriptor, ExtensionError>;

    /// Executes the command against a bounded context.
    ///
    /// The handler must be deterministic for the supplied context unless it
    /// explicitly carries a user seed. It may await other extensions, but must
    /// not perform blocking I/O.
    async fn execute(&self, context: CommandContext) -> Result<CommandEffect, ExtensionError>;
}
