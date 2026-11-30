#![allow(clippy::unused_async, clippy::unused_async_trait_impl)]
use notwig_ext_api::command::{CommandExtensionRequest, CommandExtensionResponse};
use notwig_ext_api::{
    AUDIO_SUB_EDITOR_CONTRACT, AUDIO_SUB_EDITOR_POINT, COMMAND_CONTRACT, COMMAND_POINT,
    CommandContext, CommandDescriptor, CommandEdit, CommandEffect, CommandExtension,
    CommandExtensionDispatcher, CommandFocus, CommandSelection, CoreExtensionRegistry, EP_COMMANDS,
    Extension, ExtensionContext, ExtensionError, ExtensionInstance, ExtensionManifest,
    RemoteTarget, RuntimeRequest, RuntimeResponse, evaluate_when, notwig_ext_impl, validate_when,
};

#[derive(Default)]
struct EchoCommand;

#[allow(
    clippy::unnecessary_wraps,
    clippy::unused_self,
    clippy::unused_async,
    clippy::unused_async_trait_impl
)]
#[notwig_ext_impl(CommandExtension)]
impl EchoCommand {
    async fn descriptor(&self) -> Result<CommandDescriptor, ExtensionError> {
        Ok(CommandDescriptor {
            id: "com.example.humanize".into(),
            title: "Echo".into(),
            category: "Test".into(),
            description: String::new(),
            when: None,
            default_bindings: Vec::new(),
            extension_id: None,
        })
    }

    async fn execute(&self, context: CommandContext) -> Result<CommandEffect, ExtensionError> {
        Ok(CommandEffect::Apply {
            edits: vec![CommandEdit::MidiNotes {
                clip_id: context.active_clip.expect("clip"),
                notes: context.selection.notes,
                removed: Vec::new(),
            }],
            ui: Vec::new(),
        })
    }
}

fn manifest(version: u32, with_contribution: bool) -> String {
    let contributions = if with_contribution {
        format!(
            r#",
            "contributes": [{{
                "id": "com.example.humanize",
                "point": "{COMMAND_POINT}",
                "contract": "{COMMAND_CONTRACT}",
                "title": "Humanize",
                "category": "MIDI",
                "when": "focus == midi_editor && selection.notes > 0",
                "default_bindings": ["Ctrl+Alt+H"]
            }}]"#
        )
    } else {
        String::new()
    };
    format!(
        r#"{{
            "manifest_version": {version},
            "id": "com.example.test",
            "name": "Test",
            "version": "0.1.0",
            "api_version": 10,
            "capabilities": ["command"],
            "devices": []{contributions}
        }}"#
    )
}

#[test]
fn when_expression_reads_focus_and_selection() {
    let mut context = CommandContext {
        focus: CommandFocus::MidiEditor,
        ..Default::default()
    };
    context.selection.notes = vec![notwig_core::sequencer::NoteEntity {
        id: notwig_core::NoteId::from_uuid(uuid::Uuid::from_u128(1)),
        pitch: 60,
        start: notwig_core::TimeMus::zero(),
        length: notwig_core::TimeMus::new(1, 4),
        velocity: notwig_core::Norm01(0.5),
        release_velocity: None,
        expression: std::collections::BTreeMap::default(),
    }];
    assert!(evaluate_when("focus == midi_editor && selection.notes > 0", &context).unwrap());
    assert!(!evaluate_when("focus == audio_editor", &context).unwrap());
    assert!(evaluate_when("focus != audio_editor && selection.notes >= 1", &context).unwrap());
    assert!(evaluate_when("!(focus == timeline) && (selection.notes > 0)", &context).unwrap());
    assert!(!evaluate_when("selection.time", &context).unwrap());
}

#[test]
fn when_expression_rejects_unknown_fields() {
    assert!(validate_when("mystery > 0").is_err());
    assert!(validate_when("focus == midi_editor &&").is_err());
    assert!(validate_when("focus ~ midi_editor").is_err());
}

#[test]
fn manifest_v2_accepts_command_contribution() {
    let manifest: ExtensionManifest =
        serde_json::from_str(&manifest(2, true)).expect("parse manifest");
    manifest.validate_source().expect("valid manifest");
    let contribution = manifest.command_contributions().next().expect("command");
    assert_eq!(contribution.id, "com.example.humanize");
    assert_eq!(contribution.title.as_deref(), Some("Humanize"));
}

#[test]
fn contributions_require_manifest_v2() {
    let manifest: ExtensionManifest =
        serde_json::from_str(&manifest(1, true)).expect("parse manifest");
    assert!(manifest.validate_source().is_err());
}

#[test]
fn command_runtime_registers_and_dispatches_typed_commands() {
    let mut extension = Extension::new();
    extension
        .register_extension(EP_COMMANDS, EchoCommand)
        .unwrap();

    let context = CommandContext {
        active_clip: Some(notwig_core::ClipId::from_uuid(uuid::Uuid::from_u128(2))),
        selection: CommandSelection::default(),
        ..Default::default()
    };
    let payload =
        notwig_ext_api::bitcode::serialize(&CommandExtensionRequest::execute { context }).unwrap();
    let registry = CoreExtensionRegistry::new();
    let dispatch_context = ExtensionContext::new(&registry);
    let response = <EchoCommand as ExtensionInstance<dyn CommandExtension>>::process(
        &EchoCommand,
        &dispatch_context,
        "execute",
        &payload,
    )
    .unwrap();
    let response: CommandExtensionResponse =
        notwig_ext_api::bitcode::deserialize(&response).unwrap();
    let CommandExtensionResponse::execute(result) = response else {
        panic!("wrong response variant");
    };
    assert!(matches!(result.unwrap(), CommandEffect::Apply { .. }));
}

#[test]
fn command_runtime_rejects_unknown_implementations() {
    let extension = Extension::new();
    let payload = notwig_ext_api::bitcode::serialize(&CommandExtensionRequest::descriptor)
        .expect("encode request");
    let response = extension.invoke(&RuntimeRequest {
        target: RemoteTarget::new("missing", 1),
        trait_hash: EP_COMMANDS.hash().expect("typed point"),
        abi_version: EP_COMMANDS.abi_version().expect("typed point"),
        method: "descriptor".into(),
        payload,
    });
    assert!(matches!(response, RuntimeResponse::Err(_)));
}

#[test]
fn manifest_accepts_audio_sub_editor_contribution() {
    let manifest: ExtensionManifest = serde_json::from_str(&format!(
        r#"{{
            "manifest_version": 2,
            "id": "com.example.pan",
            "name": "Pan",
            "version": "0.1.0",
            "api_version": 10,
            "capabilities": ["audio_editor"],
            "contributes": [{{
                "id": "com.example.pan.editor",
                "point": "{AUDIO_SUB_EDITOR_POINT}",
                "contract": "{AUDIO_SUB_EDITOR_CONTRACT}",
                "title": "Clip Pan",
                "category": "Audio",
                "order": 3
            }}]
        }}"#
    ))
    .expect("parse manifest");
    manifest.validate_source().expect("valid manifest");
    let contribution = manifest
        .audio_sub_editor_contributions()
        .next()
        .expect("pan sub-editor");
    assert_eq!(contribution.order, 3);
}
