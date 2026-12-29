use notwig_ext_core::commands::{CommandContext, CommandDescriptor, CommandEffect};
use notwig_ext_core::{Command, CommandKey, PACK};
use teilbar::teilbar_ext::{ExtensionContext, ExtensionError, ExtensionPoint};
use teilbar::{Runtime, RuntimeConfig};

struct Ping;

impl Command for Ping {
    fn descriptor(&self, _cx: &ExtensionContext) -> Result<CommandDescriptor, ExtensionError> {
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

    fn execute(
        &self,
        _cx: &ExtensionContext,
        _context: CommandContext,
    ) -> Result<CommandEffect, ExtensionError> {
        Ok(CommandEffect::None)
    }
}

#[test]
fn command_key_is_addressable_and_enumerable() {
    assert_eq!(
        <CommandKey<'static> as ExtensionPoint>::target_id(&CommandKey("test.ping")),
        teilbar::teilbar_ext::extension_key_target(
            "test.ping",
            <CommandKey<'static> as ExtensionPoint>::HASH
        )
    );

    let runtime = Runtime::builder(RuntimeConfig::default())
        .add_internal(PACK, |pack| {
            pack.adds(CommandKey("test.ping"), || std::sync::Arc::new(Ping));
        })
        .build()
        .expect("runtime");
    let cx = runtime.context();
    let command = cx.extension(CommandKey("test.ping"));

    let descriptor = command.descriptor(&cx).expect("descriptor");
    assert_eq!(descriptor.id, "Ping");

    let effect = command
        .execute(&cx, CommandContext::default())
        .expect("execute");
    assert_eq!(effect, CommandEffect::None);

    let commands = cx.extensions(CommandKey(""));
    assert_eq!(commands.len(), 1);
}
