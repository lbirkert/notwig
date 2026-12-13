use teilbar_ext::{Message, MessageBus};

#[derive(Message, Hash, Debug)]
enum TestMessage {
    Update(&'static str),
    Reload,
    Named { id: u32, name: String },
}

#[test]
fn derived_messages_have_value_specific_keys() {
    let bus = MessageBus::default();
    let save = TestMessage::Update("save");
    let render = TestMessage::Update("render");
    let reload = TestMessage::Reload;
    let named = TestMessage::Named {
        id: 1,
        name: "one".into(),
    };

    bus.send(save);
    assert_eq!(bus.revision(TestMessage::Update("save").message_key()), 1);
    assert_eq!(bus.revision(render.message_key()), 0);
    assert_eq!(bus.revision(reload.message_key()), 0);
    assert_eq!(bus.revision(named.message_key()), 0);
}
