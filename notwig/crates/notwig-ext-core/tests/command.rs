#![allow(clippy::unused_async, clippy::unused_async_trait_impl)]

use notwig_ext_core::extension_command::{CommandContext, CommandDescriptor, CommandEffect};
use notwig_ext_core::{
    AppEp, AudioEditorBottomPanelEp, AudioSubEditorEp, BottomPanelEp, Command, CommandsEp, PACK,
};
use teilbar::teilbar_ext::{ExtensionContext, ExtensionError, ExtensionPoint};
use teilbar::{Runtime, RuntimeConfig};

struct Ping;

impl Command for Ping {
    async fn descriptor(
        &self,
        _cx: &ExtensionContext,
    ) -> Result<CommandDescriptor, ExtensionError> {
        Ok(CommandDescriptor {
            id: "Ping".into(),
            title: "Ping".into(),
            category: "Test".into(),
            description: "Replies to a ping".into(),
            when: None,
            default_bindings: Vec::new(),
            extension_id: Some("notwig.core".into()),
        })
    }

    async fn execute(
        &self,
        _cx: &ExtensionContext,
        _context: CommandContext,
    ) -> Result<CommandEffect, ExtensionError> {
        Ok(CommandEffect::None)
    }
}

#[test]
fn command_point_keeps_its_host_id_and_is_callable() {
    assert_eq!(CommandsEp::id(), "notwig.core.commands_ep");
    assert_eq!(AppEp::id(), "notwig.core.app_ep");
    assert_eq!(BottomPanelEp::id(), "notwig.core.bottom_panel_ep");
    assert_eq!(AudioSubEditorEp::id(), "notwig.core.audio_sub_editor_ep");
    assert_eq!(
        AudioEditorBottomPanelEp::id(),
        "notwig.core.audio_editor_bottom_panel_ep"
    );

    let runtime = Runtime::builder(RuntimeConfig::default())
        .add_internal(PACK, |pack| {
            pack.defines(CommandsEp);
            pack.adds(CommandsEp, || Ping);
        })
        .build()
        .expect("runtime");
    let cx = runtime.context();
    let command = cx.extension(CommandsEp);

    let descriptor = runtime.block_on(command.descriptor()).expect("descriptor");
    assert_eq!(descriptor.id, "Ping");

    let effect = runtime
        .block_on(command.execute(CommandContext::default()))
        .expect("execute");
    assert_eq!(effect, CommandEffect::None);
}
