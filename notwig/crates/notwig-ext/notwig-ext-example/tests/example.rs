use notwig_core::Curve;
use notwig_core::Norm01;
use notwig_core::time::TimeMus;
use notwig_contracts::{
    AudioSubEditorContext, AudioSubEditorExtensionRequest, AudioSubEditorExtensionResponse,
    AudioSubEditorFrame, BottomPanelContext, BottomPanelExtensionRequest,
    BottomPanelExtensionResponse, CommandContext, CommandEdit, CommandEffect, EP_COMMANDS,
    EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR, EP_NOTWIG_BOTTOM_PANEL, Extension, ExtensionError,
    RemoteTarget, RpcTransport, RuntimeRequest, SharedRpcTransport,
};
use notwig_ext_example::{
    EXAMPLE_PANEL_ID, ExampleBottomPanel, HUMANIZE_COMMAND_ID, HumanizeCommandExtension,
    OPEN_EXAMPLE_PANEL_COMMAND_ID, OpenExamplePanelCommandExtension, PAN_SUB_EDITOR_ID,
    PanSubEditor,
};

fn pan_context() -> AudioSubEditorContext {
    use notwig_core::sequencer::AudioClipData;
    use notwig_core::{AssetId, ClipId, Db, FadeShape};
    use uuid::Uuid;

    let audio = AudioClipData {
        asset_id: AssetId::from_uuid(Uuid::from_u128(1)),
        source_start_sample: 0,
        source_end_sample: 48_000,
        gain_db: Db(0.0),
        gain_curve: None,
        pan_curve: Some(
            Curve::from_points([notwig_core::CurvePoint::new(TimeMus::zero(), 0.0)])
                .expect("curve"),
        ),
        fade_in_samples: 0,
        fade_out_samples: 0,
        fade_shape: FadeShape::Linear,
        slices: Vec::new(),
        slices_enabled: false,
    };
    AudioSubEditorContext {
        editor_id: PAN_SUB_EDITOR_ID.into(),
        revision: 1,
        clip_id: ClipId::from_uuid(Uuid::from_u128(2)),
        track_id: notwig_core::TrackId::from_uuid(Uuid::from_u128(3)),
        clip_range: notwig_core::RangeMus::new(TimeMus::zero(), TimeMus::new(4, 1)).expect("range"),
        clip: audio.into(),
        selected_slices: Vec::new(),
        time_selection: None,
        playhead: TimeMus::zero(),
        loop_range: None,
        tempo_bpm: 120.0,
        sample_rate: 48_000,
        snap_enabled: true,
        grid: TimeMus::new(1, 4),
        bar_length: TimeMus::new(4, 1),
        beat_length: TimeMus::new(1, 1),
        viewport_start: TimeMus::zero(),
        pixels_per_beat: 80.0,
        width: 400.0,
        height: 200.0,
        waveform: notwig_contracts::AudioWaveformPreview {
            columns: vec![
                notwig_contracts::AudioWaveformColumn {
                    min: -0.5,
                    max: 0.5,
                };
                400
            ],
        },
        actions: notwig_contracts::AudioSubEditorSelectionActions::default(),
        clipboard: Vec::new(),
        theme: notwig_contracts::ThemeSnapshot::default(),
        input: notwig_contracts::panel_frame::PanelInput {
            width: 400.0,
            height: 200.0,
            pixels_per_point: 1.0,
            max_texture_side: 4096,
            ..Default::default()
        },
    }
}

struct NoopTransport;

impl RpcTransport for NoopTransport {
    fn invoke(
        &self,
        _target: &RemoteTarget,
        _trait_hash: u64,
        _abi_version: u32,
        _method: &'static str,
        _payload: &[u8],
    ) -> Result<Vec<u8>, ExtensionError> {
        Err(ExtensionError::new("no transport"))
    }
}

fn guest_extension() -> Extension {
    let extension = Extension::new();
    let transport: SharedRpcTransport = std::sync::Arc::new(NoopTransport);
    extension.set_transport(transport);
    extension
}

fn draw_pan_editor(extension: &Extension, context: &AudioSubEditorContext) -> AudioSubEditorFrame {
    let payload = notwig_contracts::bitcode::serialize(&AudioSubEditorExtensionRequest::draw {
        context: context.clone(),
    })
    .expect("encode draw request");
    let response = extension.invoke(&RuntimeRequest {
        target: RemoteTarget::new(std::any::type_name::<PanSubEditor>(), 1),
        trait_hash: EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR
            .hash()
            .expect("typed point"),
        abi_version: EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR
            .abi_version()
            .expect("typed point"),
        method: "draw".into(),
        payload,
    });
    let payload = response.into_result().expect("draw response");
    let response: AudioSubEditorExtensionResponse =
        notwig_contracts::bitcode::deserialize(&payload).expect("decode draw response");
    let AudioSubEditorExtensionResponse::draw(result) = response else {
        panic!("wrong response variant");
    };
    result.expect("draw frame")
}

#[test]
fn runtime_registration_describes_contributions() {
    let manifest: notwig_contracts::ExtensionManifest =
        serde_json::from_str(include_str!("../extension.json")).expect("valid manifest");
    assert_eq!(manifest.id, "notwig.ext.example");
    assert_eq!(manifest.contributes.len(), 0);

    let mut extension = Extension::new();
    extension
        .register_extension(EP_COMMANDS, HumanizeCommandExtension)
        .unwrap();
    extension
        .register_extension(EP_COMMANDS, OpenExamplePanelCommandExtension)
        .unwrap();
    extension
        .register_extension(EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR, PanSubEditor::new())
        .unwrap();
    extension
        .register_extension(EP_NOTWIG_BOTTOM_PANEL, ExampleBottomPanel::new())
        .unwrap();

    let registrations = extension.registrations();
    let commands: Vec<_> = registrations
        .typed_interfaces
        .iter()
        .filter(|typed| typed.point == EP_COMMANDS.id())
        .collect();
    assert_eq!(commands.len(), 2);
    let command_hash = EP_COMMANDS.hash().expect("typed command point");
    let command_abi = EP_COMMANDS.abi_version().expect("typed command point");
    assert!(
        commands
            .iter()
            .all(|typed| typed.hash == command_hash && typed.abi_version == command_abi)
    );
    let sub_editors: Vec<_> = registrations
        .typed_interfaces
        .iter()
        .filter(|typed| typed.point == EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR.id())
        .collect();
    assert_eq!(sub_editors.len(), 1);
    assert_eq!(
        sub_editors[0].hash,
        EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR
            .hash()
            .expect("typed point")
    );
    assert_eq!(
        sub_editors[0].abi_version,
        EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR
            .abi_version()
            .expect("typed point")
    );
    let bottom_panels: Vec<_> = registrations
        .typed_interfaces
        .iter()
        .filter(|typed| typed.point == EP_NOTWIG_BOTTOM_PANEL.id())
        .collect();
    assert_eq!(bottom_panels.len(), 1);
    assert_eq!(
        bottom_panels[0].hash,
        EP_NOTWIG_BOTTOM_PANEL.hash().expect("typed point")
    );
    assert_eq!(
        bottom_panels[0].abi_version,
        EP_NOTWIG_BOTTOM_PANEL.abi_version().expect("typed point")
    );
    let _ = PAN_SUB_EDITOR_ID;
    let _ = EXAMPLE_PANEL_ID;
}

fn bottom_panel_context() -> BottomPanelContext {
    BottomPanelContext {
        panel_id: EXAMPLE_PANEL_ID.into(),
        revision: 1,
        input: notwig_contracts::panel_frame::PanelInput {
            width: 400.0,
            height: 200.0,
            pixels_per_point: 1.0,
            max_texture_side: 4096,
            ..Default::default()
        },
        theme: notwig_contracts::ThemeSnapshot::default(),
    }
}

#[test]
fn example_bottom_panel_draws_a_frame() {
    let mut extension = guest_extension();
    extension
        .register_extension(EP_NOTWIG_BOTTOM_PANEL, ExampleBottomPanel::new())
        .unwrap();
    let payload = notwig_contracts::bitcode::serialize(&BottomPanelExtensionRequest::draw {
        context: bottom_panel_context(),
    })
    .expect("encode draw request");
    let response = extension.invoke(&RuntimeRequest {
        target: RemoteTarget::new(std::any::type_name::<ExampleBottomPanel>(), 1),
        trait_hash: EP_NOTWIG_BOTTOM_PANEL.hash().expect("typed point"),
        abi_version: EP_NOTWIG_BOTTOM_PANEL.abi_version().expect("typed point"),
        method: "draw".into(),
        payload,
    });
    let payload = response.into_result().expect("draw response");
    let response: BottomPanelExtensionResponse =
        notwig_contracts::bitcode::deserialize(&payload).expect("decode draw response");
    let BottomPanelExtensionResponse::draw(result) = response else {
        panic!("wrong response variant");
    };
    let frame = result.expect("draw frame");
    assert_ne!(frame.panel.primitives.len(), 0);
}

#[test]
fn opening_bottom_panel_command_returns_ui_request() {
    let effect =
        notwig_contracts::block_on(OpenExamplePanelCommandExtension.execute(command_context()))
            .unwrap();
    let CommandEffect::Apply { ui, .. } = effect else {
        panic!("expected an apply effect");
    };
    assert!(matches!(
        &ui[0],
        notwig_contracts::CommandUiRequest::OpenBottomPanel { id } if id == EXAMPLE_PANEL_ID
    ));
    assert_ne!(OPEN_EXAMPLE_PANEL_COMMAND_ID, HUMANIZE_COMMAND_ID);
}

#[test]
fn pan_editor_selection_uses_shared_copy_and_paste() {
    let mut extension = guest_extension();
    extension
        .register_extension(EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR, PanSubEditor::new())
        .unwrap();
    let mut select_context = pan_context();
    select_context.actions.select_all = true;
    draw_pan_editor(&extension, &select_context);

    let mut copy_context = pan_context();
    copy_context.actions.copy = true;
    let copied = draw_pan_editor(&extension, &copy_context).clipboard;
    assert_eq!(copied.as_ref().map(Vec::len), Some(1));

    let mut paste_context = pan_context();
    paste_context.actions.paste = true;
    paste_context.actions.paste_at = TimeMus::new(2, 1);
    paste_context.clipboard = copied.expect("copied points");
    let response = draw_pan_editor(&extension, &paste_context);
    let CommandEffect::Apply { edits, .. } = response.effect else {
        panic!("expected a pan curve edit");
    };
    let CommandEdit::AudioCurves {
        pan_curve: Some(Some(curve)),
        ..
    } = &edits[0]
    else {
        panic!("expected a pan curve edit");
    };
    assert_eq!(curve.points().len(), 2);
}

#[test]
fn pan_editor_draws_the_curve_and_waveform_underlay() {
    let context = pan_context();
    let mut extension = guest_extension();
    extension
        .register_extension(EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR, PanSubEditor::new())
        .unwrap();
    let with_waveform = draw_pan_editor(&extension, &context);
    let mut empty_context = context;
    empty_context.waveform = notwig_contracts::AudioWaveformPreview::default();
    let without_waveform = draw_pan_editor(&extension, &empty_context);
    assert!(
        !with_waveform.panel.primitives.is_empty(),
        "the pan editor should draw the curve editor"
    );
    let vertices = |frame: &AudioSubEditorFrame| {
        frame
            .panel
            .primitives
            .iter()
            .map(|primitive| primitive.mesh.vertices.len())
            .sum::<usize>()
    };
    assert!(
        vertices(&with_waveform) > vertices(&without_waveform),
        "the pan editor should add a waveform underlay"
    );
}

fn command_context() -> CommandContext {
    use std::collections::BTreeMap;

    use notwig_core::{ClipId, NoteEntity, NoteId};
    use uuid::Uuid;
    let note = NoteEntity {
        id: NoteId::from_uuid(Uuid::from_u128(7)),
        pitch: 60,
        start: TimeMus::new(1, 4),
        length: TimeMus::new(1, 4),
        velocity: Norm01(0.5),
        release_velocity: None,
        expression: BTreeMap::default(),
    };
    CommandContext {
        revision: 3,
        focus: notwig_contracts::CommandFocus::MidiEditor,
        selection: notwig_contracts::CommandSelection {
            notes: vec![note],
            ..Default::default()
        },
        active_clip: Some(ClipId::from_uuid(Uuid::from_u128(9))),
        ..Default::default()
    }
}

#[test]
fn humanize_returns_note_edits() {
    let effect =
        notwig_contracts::block_on(HumanizeCommandExtension.execute(command_context())).unwrap();
    let CommandEffect::Apply { edits, .. } = effect else {
        panic!("expected an apply effect");
    };
    assert_eq!(edits.len(), 1);
    let CommandEdit::MidiNotes { notes, .. } = &edits[0] else {
        panic!("expected note edits");
    };
    assert_eq!(notes.len(), 1);
}

#[test]
fn humanize_requires_midi_context() {
    let mut context = command_context();
    context.selection.notes.clear();
    let effect = notwig_contracts::block_on(HumanizeCommandExtension.execute(context)).unwrap();
    assert!(matches!(effect, CommandEffect::Error { .. }));
}
