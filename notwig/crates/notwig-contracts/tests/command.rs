#![allow(clippy::unused_async, clippy::unused_async_trait_impl)]

use notwig_contracts::extension_command::{CommandContext, CommandDescriptor, CommandEffect};
use notwig_contracts::{
    AppEp, AudioEditorBottomPanelEp, AudioSubEditorEp, BottomPanelEp, Command, CommandsEp, PACK,
};
use teilbar::teilbar_ext::{Cx, ExtensionError, ExtensionPoint};
use teilbar::{Runtime, RuntimeConfig};

struct Ping;

impl Command for Ping {
    async fn descriptor(&self, _cx: &Cx) -> Result<CommandDescriptor, ExtensionError> {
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
        _cx: &Cx,
        _context: CommandContext,
    ) -> Result<CommandEffect, ExtensionError> {
        Ok(CommandEffect::None)
    }
}

#[test]
fn command_point_keeps_its_host_id_and_is_callable() {
    assert_eq!(CommandsEp::id(), "notwig.commands");
    assert_eq!(AppEp::id(), "notwig.app");
    assert_eq!(BottomPanelEp::id(), "notwig.bottom_panel");
    assert_eq!(AudioSubEditorEp::id(), "notwig.audio_editor.sub_editor");
    assert_eq!(
        AudioEditorBottomPanelEp::id(),
        "notwig.audio_editor_bottom_panel"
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
