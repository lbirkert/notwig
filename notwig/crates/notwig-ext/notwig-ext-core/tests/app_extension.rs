use std::sync::Arc;

use egui::emath::{Pos2, Rect, vec2};
use notwig_core::ids::{Asset, Clip, DeviceChain, Track};
use notwig_core::protocol::{Command, CommandPayload};
use notwig_core::sequencer::{AudioClipData, AudioSlice, ClipKind, ClipPayload, MidiClipData};
use notwig_core::tracks::TrackKind;
use notwig_core::{
    AssetEntry, AssetKind, Db, Id, Meta, ProjectDoc, RangeMus, SampleRate, SliceId, TimeMus, apply,
};
use notwig_contracts::{ExtensionError, Task, UiBuilder, UiInput, block_on};
use notwig_ext_core::{
    AppExtension, AppUiState, ArrangerRegion, AudioEditorBottomPanelRegion, AudioSubEditor,
    AutomationEditorRegion, AutomationEditorState, BuilderArrangerRegion, BuilderAudioEditorRegion,
    BuilderAutomationEditorRegion, BuilderDeviceEditorRegion, BuilderMidiEditorRegion,
    BuilderShellRegion, BuilderSidebarRegion, ClipEditorState, CoreUiState, DeviceEditorRegion,
    EP_CORE_ARRANGER, EP_CORE_SHELL, MidiEditorBottomPanelRegion, MidiEditorState, RuntimeView,
    ShellRegion, SidebarRegion,
};
use uuid::Uuid;

fn id<T>(n: u128) -> Id<T> {
    Id::from_uuid(Uuid::from_u128(n))
}

fn doc() -> ProjectDoc {
    let meta = Meta {
        name: "App extension".into(),
        created_utc: 0,
        modified_utc: 0,
        sample_rate: SampleRate::DEFAULT,
        tempo_bpm: 120.0,
        time_sig_num: 4,
        time_sig_den: 4,
    };
    ProjectDoc::new_template(meta, id::<Track>(1), id::<DeviceChain>(100)).unwrap()
}

struct Shell;

impl ShellRegion for Shell {
    fn draw(
        &self,
        _state: &mut CoreUiState<'_>,
        mut ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>> {
        ui.label("Shell");
        Task::ready(Ok(ui))
    }
}

struct Arranger;

impl ArrangerRegion for Arranger {
    fn draw(
        &self,
        _state: &mut CoreUiState<'_>,
        mut ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>> {
        ui.label("Arranger");
        Task::ready(Ok(ui))
    }
}

fn ctx() -> egui::Context {
    egui::Context::default()
}

fn doc_with_clip() -> ProjectDoc {
    let doc = doc();
    let track = id::<Track>(2);
    let doc = apply(
        &doc,
        &Command::new(CommandPayload::CreateTrack {
            id: track,
            chain_id: id::<DeviceChain>(102),
            kind: TrackKind::Instrument,
            name: "Track".into(),
            parent: None,
            index: None,
            color: None,
        }),
    )
    .unwrap()
    .doc;
    apply(
        &doc,
        &Command::new(CommandPayload::CreateClip {
            id: id::<Clip>(60),
            track_id: track,
            kind: ClipKind::Midi,
            range: RangeMus::new(TimeMus::zero(), TimeMus::new(4, 1)).unwrap(),
            payload: ClipPayload::Midi(MidiClipData {
                length: TimeMus::new(4, 1),
                content_start: TimeMus::zero(),
                notes: vec![notwig_core::NoteEntity {
                    id: notwig_core::NoteId::from_uuid(Uuid::from_u128(9000)),
                    pitch: 85,
                    start: TimeMus::zero(),
                    length: TimeMus::new(2, 1),
                    velocity: notwig_core::Norm01::clamped(0.8),
                    release_velocity: None,
                    expression: std::collections::BTreeMap::new(),
                }],
            }),
        }),
    )
    .unwrap()
    .doc
}

fn doc_with_audio_clip() -> ProjectDoc {
    let doc = doc();
    let track = id::<Track>(2);
    let asset = id::<Asset>(500);
    let doc = apply(
        &doc,
        &Command::new(CommandPayload::CreateTrack {
            id: track,
            chain_id: id::<DeviceChain>(102),
            kind: TrackKind::Audio,
            name: "Audio".into(),
            parent: None,
            index: None,
            color: None,
        }),
    )
    .unwrap()
    .doc;
    let doc = apply(
        &doc,
        &Command::new(CommandPayload::RegisterAsset {
            asset_id: asset,
            entry: AssetEntry {
                id: asset,
                kind: AssetKind::Audio,
                uri: "assets/test.wav".into(),
                original_name: None,
                hash: None,
                format: "wav".into(),
                sample_rate: Some(48_000),
                channels: Some(1),
                duration_samples: Some(48_000),
                original_sample_rate: Some(48_000),
                original_channels: Some(1),
            },
        }),
    )
    .unwrap()
    .doc;
    apply(
        &doc,
        &Command::new(CommandPayload::CreateClip {
            id: id::<Clip>(60),
            track_id: track,
            kind: ClipKind::Audio,
            range: RangeMus::new(TimeMus::zero(), TimeMus::new(4, 1)).unwrap(),
            payload: ClipPayload::Audio(AudioClipData {
                asset_id: asset,
                source_start_sample: 0,
                source_end_sample: 48_000,
                gain_db: Db(0.0),
                gain_curve: None,
                pan_curve: None,
                fade_in_samples: 0,
                fade_out_samples: 0,
                fade_shape: notwig_core::sequencer::FadeShape::Linear,
                slices: vec![AudioSlice {
                    id: SliceId::from_uuid(Uuid::from_u128(3000)),
                    start: TimeMus::zero(),
                    source_start_sample: 0,
                    source_end_sample: 48_000,
                    silent_prefix_samples: 0,
                    gain_db: Db(0.0),
                    asset_id: None,
                }],
                slices_enabled: true,
            }),
        }),
    )
    .unwrap()
    .doc
}

fn root() -> UiBuilder {
    UiBuilder::new(
        Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0)),
        UiInput::default(),
    )
}

#[test]
fn core_app_composes_regions() {
    let mut registry = notwig_contracts::CoreExtensionRegistry::new();
    registry
        .register(
            EP_CORE_SHELL,
            "test.shell",
            Arc::new(Shell) as Arc<dyn ShellRegion>,
        )
        .unwrap();
    registry
        .register(
            EP_CORE_ARRANGER,
            "test.arranger",
            Arc::new(Arranger) as Arc<dyn ArrangerRegion>,
        )
        .unwrap();

    let app = AppExtension::from_registry(&registry);
    let mut ui_state = AppUiState::default();
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(app.draw_with(&mut state, root())).unwrap();
    assert!(ui.size().y > 0.0);
}

#[test]
fn core_app_without_regions_draws_the_builder_shell() {
    let app = AppExtension::default();
    let mut ui_state = AppUiState::default();
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(app.draw_with(&mut state, root())).unwrap();
    let scene = ui.scene(vec2(400.0, 300.0));
    assert_eq!(scene.guest_leaves().count(), 0);
}

#[test]
fn builder_shell_does_not_emit_a_legacy_body_leaf() {
    let mut registry = notwig_contracts::CoreExtensionRegistry::new();
    registry
        .register(
            EP_CORE_SHELL,
            "test.builder-shell",
            Arc::new(BuilderShellRegion::default()) as Arc<dyn ShellRegion>,
        )
        .unwrap();
    let app = AppExtension::from_registry(&registry);
    let mut ui_state = AppUiState::default();
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(app.draw_with(&mut state, root())).unwrap();
    let scene = ui.scene(vec2(400.0, 300.0));
    assert_eq!(scene.guest_leaves().count(), 0);
}

#[test]
fn builder_shell_composes_the_sidebar() {
    let shell = BuilderShellRegion::with_regions(
        Arc::new(BuilderSidebarRegion),
        Arc::new(BuilderArrangerRegion::default()),
        Arc::new(BuilderAudioEditorRegion),
        Arc::new(BuilderMidiEditorRegion::default()),
        Arc::new(BuilderDeviceEditorRegion),
        Arc::new(BuilderAutomationEditorRegion),
    );
    let mut ui_state = AppUiState::default();
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(shell.draw(&mut state, root())).unwrap();
    let scene = ui.scene(vec2(400.0, 300.0));
    assert_eq!(scene.guest_leaves().count(), 0);
}

#[test]
fn builder_sidebar_draws_an_empty_selection() {
    let region = BuilderSidebarRegion;
    let mut ui_state = AppUiState::default();
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, root())).unwrap();
    assert!(ui.size().x > 0.0);
    assert!(ui.size().y > 0.0);
}

#[test]
fn builder_arranger_draws_the_empty_timeline() {
    let region = BuilderArrangerRegion::default();
    let mut ui_state = AppUiState::default();
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, root())).unwrap();
    assert!(ui.size().x > 0.0);
    assert!(ui.size().y > 0.0);
}

#[test]
fn builder_arranger_drags_a_clip() {
    let region = BuilderArrangerRegion::default();
    let doc = doc_with_clip();
    let runtime = RuntimeView::default();
    let context = egui::Context::default();
    let mut ui_state = AppUiState::default();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 300.0));
    let mut drag_intent = false;

    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![
                egui::Event::PointerMoved(egui::pos2(240.0, 70.0)),
                egui::Event::PointerButton {
                    pos: egui::pos2(240.0, 70.0),
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::default(),
                },
            ],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = block_on(region.draw(&mut state, root())).unwrap();
        },
    );
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![
                egui::Event::PointerMoved(egui::pos2(300.0, 70.0)),
                egui::Event::PointerButton {
                    pos: egui::pos2(300.0, 70.0),
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: egui::Modifiers::default(),
                },
            ],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = block_on(region.draw(&mut state, root())).unwrap();
        },
    );
    for intent in &ui_state.intents {
        if matches!(intent, notwig_ext_core::UiIntent::MoveClip { .. }) {
            drag_intent = true;
        }
    }
    assert!(drag_intent, "expected a MoveClip intent");
}

#[test]
fn builder_audio_editor_is_empty_without_an_open_editor() {
    let region = BuilderAudioEditorRegion;
    let mut ui_state = AppUiState::default();
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, root())).unwrap();
    assert_eq!(ui.size(), vec2(0.0, 0.0));
}

#[test]
fn builder_audio_editor_draws_an_open_clip() {
    let region = BuilderAudioEditorRegion;
    let doc = doc_with_audio_clip();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.clip_editor = Some(ClipEditorState::new(id::<Clip>(60)));
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, root())).unwrap();
    assert!(ui.size().y > 0.0);
}

#[test]
fn builder_audio_editor_selects_a_slice() {
    let region = BuilderAudioEditorRegion;
    let doc = doc_with_audio_clip();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.clip_editor = Some(ClipEditorState::new(id::<Clip>(60)));
    let slice = SliceId::from_uuid(Uuid::from_u128(3000));
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![
                egui::Event::PointerMoved(egui::pos2(20.0, 80.0)),
                egui::Event::PointerButton {
                    pos: egui::pos2(20.0, 80.0),
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::default(),
                },
            ],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let mut ui = root();
            ui.input_mut().pointer_pos = Some(egui::pos2(20.0, 80.0));
            ui.input_mut().pointer_pressed = true;
            let _ = block_on(region.draw(&mut state, ui)).unwrap();
        },
    );
    assert!(
        ui_state
            .clip_editor
            .as_ref()
            .is_some_and(|editor| editor.selected_contains(slice))
    );
}

#[test]
fn builder_audio_editor_drags_a_slice() {
    let region = BuilderAudioEditorRegion;
    let doc = doc_with_audio_clip();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.clip_editor = Some(ClipEditorState::new(id::<Clip>(60)));
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));

    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![
                egui::Event::PointerMoved(egui::pos2(20.0, 80.0)),
                egui::Event::PointerButton {
                    pos: egui::pos2(20.0, 80.0),
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::default(),
                },
            ],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let mut ui = root();
            ui.input_mut().pointer_pos = Some(egui::pos2(20.0, 80.0));
            ui.input_mut().pointer_pressed = true;
            let _ = block_on(region.draw(&mut state, ui)).unwrap();
        },
    );
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![
                egui::Event::PointerMoved(egui::pos2(60.0, 80.0)),
                egui::Event::PointerButton {
                    pos: egui::pos2(60.0, 80.0),
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: egui::Modifiers::default(),
                },
            ],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let mut ui = root();
            ui.input_mut().pointer_pos = Some(egui::pos2(60.0, 80.0));
            ui.input_mut().pointer_released = true;
            let _ = block_on(region.draw(&mut state, ui)).unwrap();
        },
    );
    assert!(
        ui_state
            .intents
            .iter()
            .any(|intent| matches!(intent, notwig_ext_core::UiIntent::SetClipSlices { .. }))
    );
}

#[test]
fn builder_midi_editor_is_empty_without_an_open_editor() {
    let region = BuilderMidiEditorRegion::default();
    let mut ui_state = AppUiState::default();
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, root())).unwrap();
    assert_eq!(ui.size(), vec2(0.0, 0.0));
}

#[test]
fn builder_midi_editor_selects_a_note() {
    let region = BuilderMidiEditorRegion::default();
    let doc = doc_with_clip();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.midi_editor = Some(MidiEditorState::new(id::<Clip>(60)));
    let note = notwig_core::NoteId::from_uuid(Uuid::from_u128(9000));
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![
                egui::Event::PointerMoved(egui::pos2(15.0, 140.0)),
                egui::Event::PointerButton {
                    pos: egui::pos2(15.0, 140.0),
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::default(),
                },
            ],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let mut ui = root();
            ui.input_mut().pointer_pos = Some(egui::pos2(15.0, 140.0));
            ui.input_mut().pointer_pressed = true;
            let _ = block_on(region.draw(&mut state, ui)).unwrap();
        },
    );
    assert!(
        ui_state
            .midi_editor
            .as_ref()
            .is_some_and(|editor| editor.selected_contains(note))
    );
}

#[test]
fn builder_midi_editor_drags_a_note() {
    let region = BuilderMidiEditorRegion::default();
    let doc = doc_with_clip();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.midi_editor = Some(MidiEditorState::new(id::<Clip>(60)));
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));

    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![
                egui::Event::PointerMoved(egui::pos2(15.0, 140.0)),
                egui::Event::PointerButton {
                    pos: egui::pos2(15.0, 140.0),
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::default(),
                },
            ],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let mut ui = root();
            ui.input_mut().pointer_pos = Some(egui::pos2(15.0, 140.0));
            ui.input_mut().pointer_pressed = true;
            let _ = block_on(region.draw(&mut state, ui)).unwrap();
        },
    );
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![
                egui::Event::PointerMoved(egui::pos2(55.0, 140.0)),
                egui::Event::PointerButton {
                    pos: egui::pos2(55.0, 140.0),
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: egui::Modifiers::default(),
                },
            ],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let mut ui = root();
            ui.input_mut().pointer_pos = Some(egui::pos2(55.0, 140.0));
            ui.input_mut().pointer_released = true;
            let _ = block_on(region.draw(&mut state, ui)).unwrap();
        },
    );
    assert!(
        ui_state
            .intents
            .iter()
            .any(|intent| matches!(intent, notwig_ext_core::UiIntent::EditMidiNotes { .. }))
    );
}

#[test]
fn builder_device_editor_draws_without_a_selection() {
    let region = BuilderDeviceEditorRegion;
    let mut ui_state = AppUiState::default();
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, root())).unwrap();
    assert!(ui.size().y > 0.0);
}

#[test]
fn builder_device_editor_draws_the_browser() {
    let region = BuilderDeviceEditorRegion;
    let mut ui_state = AppUiState::default();
    notwig_ext_core::open_device_browser(&mut ui_state, id::<Track>(2), id::<DeviceChain>(102), 0);
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, root())).unwrap();
    assert!(ui.size().y > 0.0);
}

#[test]
fn builder_shell_draws_the_help_window() {
    let region = BuilderShellRegion::with_regions(
        Arc::new(BuilderSidebarRegion),
        Arc::new(BuilderArrangerRegion::default()),
        Arc::new(BuilderAudioEditorRegion),
        Arc::new(BuilderMidiEditorRegion::default()),
        Arc::new(BuilderDeviceEditorRegion),
        Arc::new(BuilderAutomationEditorRegion),
    );
    let mut ui_state = AppUiState::default();
    ui_state.show_help = true;
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, root())).unwrap();
    assert!(ui.size().y > 0.0);
}

#[test]
fn builder_automation_editor_draws_an_open_lane() {
    let region = BuilderAutomationEditorRegion;
    let mut ui_state = AppUiState::default();
    ui_state.currently_opened = Some(notwig_ext_core::OpenedEditor::AutomationEditor);
    ui_state.automation_editor = Some(AutomationEditorState::new(
        notwig_core::AutomationLaneId::from_uuid(Uuid::from_u128(42)),
        notwig_core::Curve::new(),
    ));
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, root())).unwrap();
    assert!(ui.size().y > 0.0);
}

#[test]
fn builder_shell_emits_an_extension_panel_leaf() {
    let shell = BuilderShellRegion::with_regions(
        Arc::new(BuilderSidebarRegion),
        Arc::new(BuilderArrangerRegion::default()),
        Arc::new(BuilderAudioEditorRegion),
        Arc::new(BuilderMidiEditorRegion::default()),
        Arc::new(BuilderDeviceEditorRegion),
        Arc::new(BuilderAutomationEditorRegion),
    );
    let mut ui_state = AppUiState::default();
    ui_state.open_extension_bottom_panel("test.panel");
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(shell.draw(&mut state, root())).unwrap();
    let scene = ui.scene(vec2(400.0, 300.0));
    assert!(scene.guest_leaves().any(|(key, _)| key
        == format!(
            "{}{}",
            notwig_ext_core::EXTENSION_BOTTOM_PANEL_LEAF_PREFIX,
            "test.panel"
        )));
}

#[test]
fn builder_shell_draws_the_device_browser_window() {
    let shell = BuilderShellRegion::with_regions(
        Arc::new(BuilderSidebarRegion),
        Arc::new(BuilderArrangerRegion::default()),
        Arc::new(BuilderAudioEditorRegion),
        Arc::new(BuilderMidiEditorRegion::default()),
        Arc::new(BuilderDeviceEditorRegion),
        Arc::new(BuilderAutomationEditorRegion),
    );
    let mut ui_state = AppUiState::default();
    notwig_ext_core::open_device_browser(&mut ui_state, id::<Track>(2), id::<DeviceChain>(102), 0);
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(shell.draw(&mut state, root())).unwrap();
    assert!(ui.size().y > 0.0);
    assert!(ui_state.device_browser.is_some());
}

#[test]
fn builder_shell_draws_the_render_and_dsp_windows() {
    let shell = BuilderShellRegion::with_regions(
        Arc::new(BuilderSidebarRegion),
        Arc::new(BuilderArrangerRegion::default()),
        Arc::new(BuilderAudioEditorRegion),
        Arc::new(BuilderMidiEditorRegion::default()),
        Arc::new(BuilderDeviceEditorRegion),
        Arc::new(BuilderAutomationEditorRegion),
    );
    let mut ui_state = AppUiState::default();
    ui_state.render_open = true;
    ui_state.dsp_open = true;
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(shell.draw(&mut state, root())).unwrap();
    assert!(ui.size().y > 0.0);
}

#[test]
fn builder_shell_draws_the_project_picker() {
    let shell = BuilderShellRegion::with_regions(
        Arc::new(BuilderSidebarRegion),
        Arc::new(BuilderArrangerRegion::default()),
        Arc::new(BuilderAudioEditorRegion),
        Arc::new(BuilderMidiEditorRegion::default()),
        Arc::new(BuilderDeviceEditorRegion),
        Arc::new(BuilderAutomationEditorRegion),
    );
    let mut ui_state = AppUiState::default();
    let doc = doc();
    let mut runtime = RuntimeView::default();
    runtime.project_picker = Some(notwig_ext_core::runtime::ProjectPickerView {
        epoch: 3,
        action: notwig_ext_core::ProjectPickerAction::SaveAs,
        projects: vec!["Demo".into()],
        loading: false,
        error: None,
        suggested_name: "Demo".into(),
    });
    let context = ctx();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(shell.draw(&mut state, root())).unwrap();
    assert!(ui.size().y > 0.0);
}

#[test]
fn builder_shell_draws_the_settings_window() {
    let shell = BuilderShellRegion::with_regions(
        Arc::new(BuilderSidebarRegion),
        Arc::new(BuilderArrangerRegion::default()),
        Arc::new(BuilderAudioEditorRegion),
        Arc::new(BuilderMidiEditorRegion::default()),
        Arc::new(BuilderDeviceEditorRegion),
        Arc::new(BuilderAutomationEditorRegion),
    );
    let mut ui_state = AppUiState::default();
    ui_state.settings_open = true;
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(shell.draw(&mut state, root())).unwrap();
    assert!(ui.size().y > 0.0);
}

#[test]
fn builder_settings_extension_indexes_add_and_remove() {
    let shell = BuilderShellRegion::with_regions(
        Arc::new(BuilderSidebarRegion),
        Arc::new(BuilderArrangerRegion::default()),
        Arc::new(BuilderAudioEditorRegion),
        Arc::new(BuilderMidiEditorRegion::default()),
        Arc::new(BuilderDeviceEditorRegion),
        Arc::new(BuilderAutomationEditorRegion),
    );
    let mut ui_state = AppUiState::default();
    ui_state.settings_open = true;
    ui_state.settings_category = notwig_ext_core::SettingsCategory::Extensions;
    ui_state.extension_index_input = "https://b.example/index.json".into();
    let mut runtime = RuntimeView {
        extension_indexes: vec!["https://a.example/index.json".into()],
        ..RuntimeView::default()
    };
    let doc = doc();
    let context = ctx();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0));

    let mut add_rect = None;
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let ui = block_on(shell.draw(&mut state, root())).unwrap();
            let scene = ui.scene(egui::vec2(400.0, 300.0));
            add_rect = find_placed_button(&scene.root, "Add index");
        },
    );
    let add_rect = add_rect.expect("add index button");
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![egui::Event::PointerMoved(add_rect.center())],
            ..Default::default()
        },
        |ctx| {
            let input = UiInput {
                pointer_pos: Some(add_rect.center()),
                pointer_pressed: true,
                ..Default::default()
            };
            let ui = UiBuilder::new(
                egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0)),
                input,
            );
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = block_on(shell.draw(&mut state, ui)).unwrap();
        },
    );
    assert!(ui_state.intents.iter().any(|intent| matches!(
        intent,
        notwig_ext_core::UiIntent::SetExtensionIndexes { indexes }
            if indexes.len() == 2
                && indexes.contains(&"https://a.example/index.json".into())
                && indexes.contains(&"https://b.example/index.json".into())
    )));

    runtime
        .extension_indexes
        .push("https://b.example/index.json".into());
    let mut remove_rect = None;
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let ui = block_on(shell.draw(&mut state, root())).unwrap();
            let scene = ui.scene(egui::vec2(400.0, 300.0));
            remove_rect = find_placed_button(&scene.root, "Remove");
        },
    );
    let remove_rect = remove_rect.expect("remove index button");
    ui_state.intents.clear();
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![egui::Event::PointerMoved(remove_rect.center())],
            ..Default::default()
        },
        |ctx| {
            let input = UiInput {
                pointer_pos: Some(remove_rect.center()),
                pointer_pressed: true,
                ..Default::default()
            };
            let ui = UiBuilder::new(
                egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0)),
                input,
            );
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = block_on(shell.draw(&mut state, ui)).unwrap();
        },
    );
    assert!(
        ui_state.intents.iter().any(|intent| matches!(
            intent,
            notwig_ext_core::UiIntent::SetExtensionIndexes { indexes }
                if indexes.len() == 1
                    && indexes[0] == "https://b.example/index.json"
        )),
        "intents: {:?}",
        ui_state.intents
    );

    let mut refresh_rect = None;
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let ui = block_on(shell.draw(&mut state, root())).unwrap();
            let scene = ui.scene(egui::vec2(400.0, 300.0));
            refresh_rect = find_placed_button(&scene.root, "Refresh");
        },
    );
    let refresh_rect = refresh_rect.expect("refresh index button");
    ui_state.intents.clear();
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![egui::Event::PointerMoved(refresh_rect.center())],
            ..Default::default()
        },
        |ctx| {
            let input = UiInput {
                pointer_pos: Some(refresh_rect.center()),
                pointer_pressed: true,
                ..Default::default()
            };
            let ui = UiBuilder::new(
                egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0)),
                input,
            );
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = block_on(shell.draw(&mut state, ui)).unwrap();
        },
    );
    assert!(
        ui_state
            .intents
            .iter()
            .any(|intent| matches!(intent, notwig_ext_core::UiIntent::RefreshExtensionIndex)),
        "intents: {:?}",
        ui_state.intents
    );
}

#[test]
fn builder_sidebar_draws_clip_and_time_selections() {
    let region = BuilderSidebarRegion;
    let doc = doc_with_clip();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state
        .state
        .selection
        .select_clip(id::<Clip>(60), id::<Track>(2), false);
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, root())).unwrap();
    assert!(ui.size().y > 0.0);

    ui_state.state.selection.select_time(
        RangeMus::new(TimeMus::zero(), TimeMus::new(2, 1)).unwrap(),
        &[id::<Track>(2)],
    );
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, root())).unwrap();
    assert!(ui.size().y > 0.0);
}

#[test]
fn builder_arranger_ruler_sets_the_play_start() {
    let region = BuilderArrangerRegion::default();
    let doc = doc_with_clip();
    let runtime = RuntimeView::default();
    let context = egui::Context::default();
    let mut ui_state = AppUiState::default();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 300.0));
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![
                egui::Event::PointerMoved(egui::pos2(300.0, 10.0)),
                egui::Event::PointerButton {
                    pos: egui::pos2(300.0, 10.0),
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::default(),
                },
            ],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = block_on(region.draw(&mut state, root())).unwrap();
        },
    );
    assert!(
        ui_state
            .intents
            .iter()
            .any(|intent| matches!(intent, notwig_ext_core::UiIntent::SetPlayStart(_)))
    );
}

#[test]
fn builder_arranger_resizes_a_clip() {
    let region = BuilderArrangerRegion::default();
    let doc = doc_with_clip();
    let runtime = RuntimeView::default();
    let context = egui::Context::default();
    let mut ui_state = AppUiState::default();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 300.0));
    for (x, pressed) in [(398.0, true), (450.0, false)] {
        let _ = context.run(
            egui::RawInput {
                screen_rect: Some(screen),
                events: vec![
                    egui::Event::PointerMoved(egui::pos2(x, 70.0)),
                    egui::Event::PointerButton {
                        pos: egui::pos2(x, 70.0),
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::default(),
                    },
                ],
                ..Default::default()
            },
            |ctx| {
                let mut state = CoreUiState {
                    ui: &mut ui_state,
                    doc: &doc,
                    runtime: &runtime,
                    ctx,
                };
                let _ = block_on(region.draw(&mut state, root())).unwrap();
            },
        );
    }
    assert!(
        ui_state
            .intents
            .iter()
            .any(|intent| matches!(intent, notwig_ext_core::UiIntent::EditClipRange { .. }))
    );
}

#[test]
fn builder_midi_editor_edits_velocity() {
    let region = BuilderMidiEditorRegion::default();
    let doc = doc_with_clip();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.midi_editor = Some(MidiEditorState::new(id::<Clip>(60)));
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    for (y, pressed) in [(250.0, true), (240.0, false)] {
        let _ = context.run(
            egui::RawInput {
                screen_rect: Some(screen),
                events: vec![
                    egui::Event::PointerMoved(egui::pos2(12.0, y)),
                    egui::Event::PointerButton {
                        pos: egui::pos2(12.0, y),
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::default(),
                    },
                ],
                ..Default::default()
            },
            |ctx| {
                let mut state = CoreUiState {
                    ui: &mut ui_state,
                    doc: &doc,
                    runtime: &runtime,
                    ctx,
                };
                let _ = block_on(region.draw(&mut state, root())).unwrap();
            },
        );
    }
    assert!(
        ui_state
            .intents
            .iter()
            .any(|intent| matches!(intent, notwig_ext_core::UiIntent::EditMidiNotes { .. }))
    );
}

#[test]
fn builder_midi_editor_resizes_a_note() {
    let region = BuilderMidiEditorRegion::default();
    let doc = doc_with_clip();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.midi_editor = Some(MidiEditorState::new(id::<Clip>(60)));
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    for (x, pressed) in [(167.0, true), (210.0, false)] {
        let _ = context.run(
            egui::RawInput {
                screen_rect: Some(screen),
                events: vec![
                    egui::Event::PointerMoved(egui::pos2(x, 140.0)),
                    egui::Event::PointerButton {
                        pos: egui::pos2(x, 140.0),
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::default(),
                    },
                ],
                ..Default::default()
            },
            |ctx| {
                let mut state = CoreUiState {
                    ui: &mut ui_state,
                    doc: &doc,
                    runtime: &runtime,
                    ctx,
                };
                let _ = block_on(region.draw(&mut state, root())).unwrap();
            },
        );
    }
    assert!(
        ui_state
            .intents
            .iter()
            .any(|intent| matches!(intent, notwig_ext_core::UiIntent::EditMidiNotes { .. }))
    );
}

#[test]
fn builder_midi_editor_creates_a_note_on_double_click() {
    let region = BuilderMidiEditorRegion::default();
    let doc = doc_with_clip();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.midi_editor = Some(MidiEditorState::new(id::<Clip>(60)));
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    let pos = egui::pos2(200.0, 100.0);
    let frames: [(f64, Vec<egui::Event>); 5] = [
        (0.0, vec![egui::Event::PointerMoved(pos)]),
        (
            0.1,
            vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::default(),
            }],
        ),
        (
            0.11,
            vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::default(),
            }],
        ),
        (
            0.2,
            vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::default(),
            }],
        ),
        (
            0.21,
            vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::default(),
            }],
        ),
    ];
    for (time, events) in frames {
        let _ = context.run(
            egui::RawInput {
                screen_rect: Some(screen),
                time: Some(time),
                events,
                ..Default::default()
            },
            |ctx| {
                let mut state = CoreUiState {
                    ui: &mut ui_state,
                    doc: &doc,
                    runtime: &runtime,
                    ctx,
                };
                let _ = block_on(region.draw(&mut state, root())).unwrap();
            },
        );
    }
    assert!(
        ui_state
            .intents
            .iter()
            .any(|intent| matches!(intent, notwig_ext_core::UiIntent::CreateMidiNote { .. }))
    );
}

#[test]
fn builder_arranger_creates_a_clip_on_double_click() {
    let region = BuilderArrangerRegion::default();
    let doc = doc_with_clip();
    let runtime = RuntimeView::default();
    let context = egui::Context::default();
    let mut ui_state = AppUiState::default();
    ui_state.state.viewport.pixels_per_beat = 20.0;
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 300.0));
    let pos = egui::pos2(350.0, 70.0);
    let frames = [
        (0.0, vec![egui::Event::PointerMoved(pos)]),
        (0.1, vec![pointer_event(pos, true)]),
        (0.11, vec![pointer_event(pos, false)]),
        (0.2, vec![pointer_event(pos, true)]),
        (0.21, vec![pointer_event(pos, false)]),
    ];
    for (time, events) in frames {
        let _ = context.run(
            egui::RawInput {
                screen_rect: Some(screen),
                time: Some(time),
                events,
                ..Default::default()
            },
            |ctx| {
                let mut state = CoreUiState {
                    ui: &mut ui_state,
                    doc: &doc,
                    runtime: &runtime,
                    ctx,
                };
                let _ = block_on(region.draw(&mut state, root())).unwrap();
            },
        );
    }
    assert!(
        ui_state
            .intents
            .iter()
            .any(|intent| matches!(intent, notwig_ext_core::UiIntent::CreateMidiClip { .. }))
    );
}

fn pointer_event(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::default(),
    }
}

#[test]
fn builder_arranger_drags_a_time_selection() {
    let region = BuilderArrangerRegion::default();
    let doc = doc_with_clip();
    let runtime = RuntimeView::default();
    let context = egui::Context::default();
    let mut ui_state = AppUiState::default();
    ui_state.state.viewport.pixels_per_beat = 20.0;
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    let frames = [
        (
            0.0,
            vec![egui::Event::PointerMoved(egui::pos2(350.0, 70.0))],
        ),
        (0.1, vec![pointer_event(egui::pos2(350.0, 70.0), true)]),
        (
            0.2,
            vec![egui::Event::PointerMoved(egui::pos2(380.0, 70.0))],
        ),
        (0.3, vec![pointer_event(egui::pos2(380.0, 70.0), false)]),
    ];
    for (time, events) in frames {
        let _ = context.run(
            egui::RawInput {
                screen_rect: Some(screen),
                time: Some(time),
                events,
                ..Default::default()
            },
            |ctx| {
                let mut state = CoreUiState {
                    ui: &mut ui_state,
                    doc: &doc,
                    runtime: &runtime,
                    ctx,
                };
                let _ = block_on(region.draw(&mut state, root())).unwrap();
            },
        );
    }
    assert!(ui_state.state.selection.time.is_some());
}

#[test]
fn builder_midi_editor_deletes_a_note_on_double_click() {
    let region = BuilderMidiEditorRegion::default();
    let doc = doc_with_clip();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.midi_editor = Some(MidiEditorState::new(id::<Clip>(60)));
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    let pos = egui::pos2(80.0, 140.0);
    let frames = [
        (0.0, vec![egui::Event::PointerMoved(pos)]),
        (0.1, vec![pointer_event(pos, true)]),
        (0.11, vec![pointer_event(pos, false)]),
        (0.2, vec![pointer_event(pos, true)]),
        (0.21, vec![pointer_event(pos, false)]),
    ];
    for (time, events) in frames {
        let _ = context.run(
            egui::RawInput {
                screen_rect: Some(screen),
                time: Some(time),
                events,
                ..Default::default()
            },
            |ctx| {
                let mut state = CoreUiState {
                    ui: &mut ui_state,
                    doc: &doc,
                    runtime: &runtime,
                    ctx,
                };
                let _ = block_on(region.draw(&mut state, root())).unwrap();
            },
        );
    }
    assert!(ui_state.intents.iter().any(|intent| matches!(
        intent,
        notwig_ext_core::UiIntent::EditMidiNotes { removed, .. } if !removed.is_empty()
    )));
}

#[test]
fn builder_midi_editor_marquee_selects_notes() {
    let region = BuilderMidiEditorRegion::default();
    let doc = doc_with_clip();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.midi_editor = Some(MidiEditorState::new(id::<Clip>(60)));
    let note = notwig_core::NoteId::from_uuid(Uuid::from_u128(9000));
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    let frames = [
        (
            0.0,
            vec![egui::Event::PointerMoved(egui::pos2(40.0, 128.0))],
        ),
        (0.1, vec![pointer_event(egui::pos2(40.0, 128.0), true)]),
        (
            0.2,
            vec![egui::Event::PointerMoved(egui::pos2(200.0, 150.0))],
        ),
        (0.3, vec![pointer_event(egui::pos2(200.0, 150.0), false)]),
    ];
    for (time, events) in frames {
        let _ = context.run(
            egui::RawInput {
                screen_rect: Some(screen),
                time: Some(time),
                events,
                ..Default::default()
            },
            |ctx| {
                let mut state = CoreUiState {
                    ui: &mut ui_state,
                    doc: &doc,
                    runtime: &runtime,
                    ctx,
                };
                let _ = block_on(region.draw(&mut state, root())).unwrap();
            },
        );
    }
    assert!(
        ui_state
            .midi_editor
            .as_ref()
            .is_some_and(|editor| editor.selected_contains(note))
    );
}

#[test]
fn builder_audio_editor_drags_a_range_selection() {
    let region = BuilderAudioEditorRegion;
    let doc = doc_with_audio_clip();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    let mut editor = ClipEditorState::new(id::<Clip>(60));
    editor.sub_editor = AudioSubEditor::Gain;
    ui_state.clip_editor = Some(editor);
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    let frames = [
        (0.0, vec![egui::Event::PointerMoved(egui::pos2(50.0, 80.0))]),
        (0.1, vec![pointer_event(egui::pos2(50.0, 80.0), true)]),
        (
            0.2,
            vec![egui::Event::PointerMoved(egui::pos2(200.0, 80.0))],
        ),
        (0.3, vec![pointer_event(egui::pos2(200.0, 80.0), false)]),
    ];
    for (time, events) in frames {
        let _ = context.run(
            egui::RawInput {
                screen_rect: Some(screen),
                time: Some(time),
                events,
                ..Default::default()
            },
            |ctx| {
                let mut state = CoreUiState {
                    ui: &mut ui_state,
                    doc: &doc,
                    runtime: &runtime,
                    ctx,
                };
                let mut ui = root();
                ui.input_mut().pointer_pos = Some(egui::pos2(50.0, 80.0));
                let _ = block_on(region.draw(&mut state, ui)).unwrap();
            },
        );
    }
    assert!(
        ui_state
            .clip_editor
            .as_ref()
            .is_some_and(|editor| editor.bar_selection().is_some())
    );
}

#[test]
fn builder_audio_editor_emits_an_extension_sub_editor_leaf() {
    let region = BuilderAudioEditorRegion;
    let doc = doc_with_audio_clip();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    let mut editor = ClipEditorState::new(id::<Clip>(60));
    editor.sub_editor = AudioSubEditor::Extension("test.editor".into());
    ui_state.clip_editor = Some(editor);
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, root())).unwrap();
    let scene = ui.scene(vec2(400.0, 300.0));
    assert!(scene.guest_leaves().any(|(key, _)| key
        == format!(
            "{}{}:{}",
            notwig_ext_core::AUDIO_SUB_EDITOR_LEAF_PREFIX,
            id::<Clip>(60),
            "test.editor"
        )));
}

#[test]
fn builder_shell_draws_the_recovery_window() {
    let shell = BuilderShellRegion::with_regions(
        Arc::new(BuilderSidebarRegion),
        Arc::new(BuilderArrangerRegion::default()),
        Arc::new(BuilderAudioEditorRegion),
        Arc::new(BuilderMidiEditorRegion::default()),
        Arc::new(BuilderDeviceEditorRegion),
        Arc::new(BuilderAutomationEditorRegion),
    );
    let mut ui_state = AppUiState::default();
    let doc = doc();
    let runtime = RuntimeView {
        recovery: Some(notwig_ext_core::RecoveryView {
            project_name: "Demo".into(),
            bundle: Some("demo.notwig".into()),
            error: Some("Could not read the last autosave.".into()),
            candidates: vec![notwig_ext_core::RecoveryCandidateView {
                bundle: "demo.notwig".into(),
                project_name: "Demo".into(),
                autosave_count: 3,
            }],
            selected: Some("demo.notwig".into()),
        }),
        ..RuntimeView::default()
    };
    let context = ctx();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(shell.draw(&mut state, root())).unwrap();
    assert!(ui.size().y > 0.0);
}

fn find_placed_label(
    node: &notwig_ext_core::ui_layout::PlacedNode,
    text: &str,
) -> Option<egui::Rect> {
    if let notwig_ext_core::ui_layout::PlacedKind::Label {
        text: node_text, ..
    } = &node.kind
        && node_text == text
    {
        return Some(node.rect);
    }
    node.children
        .iter()
        .find_map(|child| find_placed_label(child, text))
}

fn find_placed_button(
    node: &notwig_ext_core::ui_layout::PlacedNode,
    text: &str,
) -> Option<egui::Rect> {
    if let notwig_ext_core::ui_layout::PlacedKind::Button {
        text: node_text, ..
    } = &node.kind
        && node_text == text
    {
        return Some(node.rect);
    }
    node.children
        .iter()
        .find_map(|child| find_placed_button(child, text))
}

#[test]
#[allow(clippy::items_after_statements)]
fn shell_layout_stays_within_the_root_rect() {
    let shell = BuilderShellRegion::with_regions(
        Arc::new(BuilderSidebarRegion),
        Arc::new(BuilderArrangerRegion::default()),
        Arc::new(BuilderAudioEditorRegion),
        Arc::new(BuilderMidiEditorRegion::default()),
        Arc::new(BuilderDeviceEditorRegion),
        Arc::new(BuilderAutomationEditorRegion),
    );
    let mut ui_state = AppUiState::default();
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let root_size = egui::vec2(1280.0, 900.0);
    let ui = block_on(shell.draw(
        &mut state,
        UiBuilder::new(
            egui::Rect::from_min_size(egui::Pos2::ZERO, root_size),
            UiInput::default(),
        ),
    ))
    .unwrap();
    let scene = ui.scene(root_size);
    assert_eq!(scene.size, root_size);
    let app_title = find_placed_label(&scene.root, "NOTWIG").expect("app bar title");
    assert!(app_title.top() >= 0.0 && app_title.bottom() <= 28.0);
    let file = find_placed_label(&scene.root, "FILE").expect("top bar file menu");
    assert!(file.top() >= 28.0 && file.bottom() <= 62.0);
    let body_floor = 900.0 - 40.0;
    assert!(
        find_placed_label(&scene.root, "Hide Device Editor")
            .expect("status bar action")
            .bottom()
            <= body_floor + 40.0
    );
}

#[test]
fn builder_automation_editor_adds_a_point_on_double_click() {
    let region = BuilderAutomationEditorRegion;
    let mut ui_state = AppUiState::default();
    ui_state.automation_editor = Some(AutomationEditorState::new(
        notwig_core::AutomationLaneId::from_uuid(Uuid::from_u128(51)),
        notwig_core::Curve::new(),
    ));
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    let pos = egui::pos2(200.0, 114.0);
    for pressed in [true, false, true, false] {
        let _ = context.run(
            egui::RawInput {
                screen_rect: Some(screen),
                events: vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::default(),
                    },
                ],
                ..Default::default()
            },
            |ctx| {
                let mut state = CoreUiState {
                    ui: &mut ui_state,
                    doc: &doc,
                    runtime: &runtime,
                    ctx,
                };
                let _ = block_on(region.draw(&mut state, root())).unwrap();
            },
        );
    }
    assert_eq!(
        ui_state
            .automation_editor
            .as_ref()
            .map_or(0, |editor| editor.curve.len()),
        1
    );
    assert!(
        ui_state
            .intents
            .iter()
            .any(|intent| matches!(intent, notwig_ext_core::UiIntent::SetAutomationCurve { .. }))
    );
}

#[test]
fn builder_automation_editor_drags_a_point() {
    let region = BuilderAutomationEditorRegion;
    let mut ui_state = AppUiState::default();
    let curve = notwig_core::Curve::from_points([
        notwig_core::CurvePoint::new(notwig_core::TimeMus::new(0, 1), 0.2),
        notwig_core::CurvePoint::new(notwig_core::TimeMus::new(2, 1), 0.5),
        notwig_core::CurvePoint::new(notwig_core::TimeMus::new(4, 1), 0.8),
    ])
    .unwrap();
    ui_state.automation_editor = Some(AutomationEditorState::new(
        notwig_core::AutomationLaneId::from_uuid(Uuid::from_u128(52)),
        curve,
    ));
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    for (pos, pressed) in [
        (egui::pos2(200.0, 172.0), true),
        (egui::pos2(240.0, 129.0), false),
    ] {
        let _ = context.run(
            egui::RawInput {
                screen_rect: Some(screen),
                events: vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::default(),
                    },
                ],
                ..Default::default()
            },
            |ctx| {
                let mut state = CoreUiState {
                    ui: &mut ui_state,
                    doc: &doc,
                    runtime: &runtime,
                    ctx,
                };
                let _ = block_on(region.draw(&mut state, root())).unwrap();
            },
        );
    }
    let editor = ui_state.automation_editor.as_ref().expect("editor");
    let moved = editor.curve.points()[1];
    assert!(moved.time.as_f64() > 2.0);
    assert!(moved.value > 0.5);
}

#[test]
fn builder_automation_editor_deletes_selected_points() {
    let region = BuilderAutomationEditorRegion;
    let mut ui_state = AppUiState::default();
    let curve = notwig_core::Curve::from_points([
        notwig_core::CurvePoint::new(notwig_core::TimeMus::new(0, 1), 0.2),
        notwig_core::CurvePoint::new(notwig_core::TimeMus::new(2, 1), 0.5),
    ])
    .unwrap();
    let mut editor = AutomationEditorState::new(
        notwig_core::AutomationLaneId::from_uuid(Uuid::from_u128(53)),
        curve,
    );
    editor.selected.insert(0);
    ui_state.automation_editor = Some(editor);
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![egui::Event::Key {
                key: egui::Key::Delete,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::default(),
            }],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = block_on(region.draw(&mut state, root())).unwrap();
        },
    );
    assert_eq!(
        ui_state
            .automation_editor
            .as_ref()
            .map_or(0, |editor| editor.curve.len()),
        1
    );
}

fn doc_with_automation_lane() -> (
    ProjectDoc,
    notwig_core::TrackId,
    notwig_core::AutomationLaneId,
) {
    let doc = doc_with_clip();
    let track_id = id::<Track>(2);
    let lane_id = notwig_core::AutomationLaneId::from_uuid(Uuid::from_u128(77));
    let lane = notwig_core::AutomationLane {
        id: lane_id,
        track_id,
        target: notwig_core::AutomationTarget::Track {
            track_id,
            param: notwig_core::TrackParam::Pan,
        },
        value_min: -1.0,
        value_max: 1.0,
        bipolar: true,
        curve: notwig_core::Curve::from_points([
            notwig_core::CurvePoint::new(TimeMus::zero(), -1.0),
            notwig_core::CurvePoint::new(TimeMus::new(4, 1), 1.0),
        ])
        .unwrap(),
    };
    let doc = apply(
        &doc,
        &Command::new(CommandPayload::CreateAutomationLane { lane }),
    )
    .unwrap()
    .doc;
    (doc, track_id, lane_id)
}

#[test]
fn builder_arranger_draws_automation_lane_rows() {
    let region = BuilderArrangerRegion::default();
    let (doc, track_id, _) = doc_with_automation_lane();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.automation_visible_tracks.insert(track_id);
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, root())).unwrap();
    let scene = ui.scene(vec2(400.0, 300.0));
    assert!(find_placed_label(&scene.root, "Pan automation · ±").is_some());
}

#[test]
fn builder_arranger_opens_automation_editor_on_lane_double_click() {
    let region = BuilderArrangerRegion::default();
    let (doc, track_id, lane_id) = doc_with_automation_lane();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.automation_visible_tracks.insert(track_id);
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    let pos = egui::pos2(250.0, 104.0);
    for pressed in [true, false, true, false] {
        let _ = context.run(
            egui::RawInput {
                screen_rect: Some(screen),
                events: vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::default(),
                    },
                ],
                ..Default::default()
            },
            |ctx| {
                let mut state = CoreUiState {
                    ui: &mut ui_state,
                    doc: &doc,
                    runtime: &runtime,
                    ctx,
                };
                let _ = block_on(region.draw(&mut state, root())).unwrap();
            },
        );
    }
    assert_eq!(
        ui_state
            .automation_editor
            .as_ref()
            .map(|editor| editor.lane_id),
        Some(lane_id)
    );
}

#[test]
fn builder_arranger_creates_automation_lanes_from_the_track_menu() {
    let region = BuilderArrangerRegion::default();
    let doc = doc_with_clip();
    let track_id = id::<Track>(2);
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    let header = egui::pos2(50.0, 70.0);
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![
                egui::Event::PointerMoved(header),
                egui::Event::PointerButton {
                    pos: header,
                    button: egui::PointerButton::Secondary,
                    pressed: true,
                    modifiers: egui::Modifiers::default(),
                },
            ],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = block_on(region.draw(&mut state, root())).unwrap();
        },
    );
    let mut menu_item = None;
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let ui = block_on(region.draw(&mut state, root())).unwrap();
            let scene = ui.scene(egui::vec2(400.0, 300.0));
            menu_item = find_placed_button(&scene.root, "Automate pan");
        },
    );
    let menu_item = menu_item.expect("track menu should offer pan automation");
    let pos = menu_item.center();
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::default(),
                },
            ],
            ..Default::default()
        },
        |ctx| {
            let input = UiInput {
                pointer_pos: Some(pos),
                pointer_pressed: true,
                ..Default::default()
            };
            let ui = UiBuilder::new(
                egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0)),
                input,
            );
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = block_on(region.draw(&mut state, ui)).unwrap();
        },
    );
    assert!(ui_state.intents.iter().any(|intent| matches!(
        intent,
        notwig_ext_core::UiIntent::CreateAutomationLane {
            lane: notwig_core::AutomationLane {
                track_id: created_track,
                target: notwig_core::AutomationTarget::Track {
                    param: notwig_core::TrackParam::Pan,
                    ..
                },
                ..
            }
        } if *created_track == track_id
    )));
    assert!(ui_state.automation_visible_tracks.contains(&track_id));
}

#[test]
fn builder_device_editor_drags_devices_to_reorder() {
    let region = BuilderDeviceEditorRegion;
    let track = id::<Track>(2);
    let chain = id::<DeviceChain>(102);
    let mut doc = doc_with_clip();
    let devices = [
        (id::<notwig_core::ids::Device>(301), "A"),
        (id::<notwig_core::ids::Device>(302), "B"),
        (id::<notwig_core::ids::Device>(303), "C"),
    ];
    for (device_id, name) in devices {
        doc = apply(
            &doc,
            &Command::new(CommandPayload::InsertDevice {
                id: device_id,
                type_id: notwig_core::dsp::stock::TOOL_TYPE_ID.to_owned(),
                version: None,
                kind: notwig_core::DeviceKind::AudioFx,
                target_chain: chain,
                index: None,
                child_chain_ids: Vec::new(),
                name: Some(name.to_owned()),
            }),
        )
        .unwrap()
        .doc;
    }
    let mut ui_state = AppUiState::default();
    ui_state.currently_opened = Some(notwig_ext_core::OpenedEditor::DeviceEditor);
    ui_state.state.selection.select_track(track, false);
    ui_state
        .state
        .selection
        .select_device(devices[0].0, track, false);
    let runtime = RuntimeView::default();
    let context = ctx();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(600.0, 300.0));
    let mut cards = None;
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let ui = block_on(region.draw(&mut state, root())).unwrap();
            let scene = ui.scene(egui::vec2(600.0, 300.0));
            cards = Some((
                find_placed_button(&scene.root, "A").expect("A card"),
                find_placed_button(&scene.root, "C").expect("C card"),
            ));
        },
    );
    let (first, last) = cards.expect("device cards");
    let mut drop_line = false;
    for (frame, (pos, button)) in [
        (first.center(), Some((true, egui::PointerButton::Primary))),
        (egui::pos2(last.right() - 1.0, last.center().y), None),
        (
            egui::pos2(last.right() - 1.0, last.center().y),
            Some((false, egui::PointerButton::Primary)),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let events = if let Some((pressed, button)) = button {
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button,
                    pressed,
                    modifiers: egui::Modifiers::default(),
                },
            ]
        } else {
            vec![egui::Event::PointerMoved(pos)]
        };
        let _ = context.run(
            egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            },
            |ctx| {
                let mut state = CoreUiState {
                    ui: &mut ui_state,
                    doc: &doc,
                    runtime: &runtime,
                    ctx,
                };
                let ui = block_on(region.draw(&mut state, root())).unwrap();
                if frame == 1 {
                    fn scan(node: &notwig_ext_core::ui_layout::PlacedNode) -> bool {
                        if let notwig_ext_core::ui_layout::PlacedKind::Shape {
                            shape:
                                notwig_ext_core::ui_layout::UiShape::Rect {
                                    rect,
                                    fill: Some(fill),
                                    ..
                                },
                        } = &node.kind
                            && rect.width() <= 2.0
                            && fill.r == 255
                            && fill.g == 154
                            && fill.b == 46
                        {
                            return true;
                        }
                        node.children.iter().any(scan)
                    }
                    drop_line = scan(&ui.scene(egui::vec2(600.0, 300.0)).root);
                }
            },
        );
    }
    assert!(drop_line, "drag should paint a drop target line");
    assert!(ui_state.intents.iter().any(|intent| matches!(
        intent,
        notwig_ext_core::UiIntent::MoveDevice {
            device_id,
            to_chain,
            index: 2,
        } if *device_id == devices[0].0 && *to_chain == chain
    )));
}

#[test]
fn builder_audio_editor_trims_clip_start_with_alt_bypassing_snap() {
    let region = BuilderAudioEditorRegion;
    let doc = doc_with_audio_clip();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.clip_editor = Some(ClipEditorState::new(id::<Clip>(60)));
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    for (pos, pressed) in [
        (egui::pos2(7.0, 100.0), true),
        (egui::pos2(60.0, 100.0), false),
    ] {
        let _ = context.run(
            egui::RawInput {
                screen_rect: Some(screen),
                events: vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers {
                            alt: true,
                            ..Default::default()
                        },
                    },
                ],
                ..Default::default()
            },
            |ctx| {
                let mut state = CoreUiState {
                    ui: &mut ui_state,
                    doc: &doc,
                    runtime: &runtime,
                    ctx,
                };
                let _ = block_on(region.draw(&mut state, root())).unwrap();
            },
        );
    }
    assert!(ui_state.intents.iter().any(|intent| matches!(
        intent,
        notwig_ext_core::UiIntent::SetClipRange { clip_id, range }
            if *clip_id == id::<Clip>(60)
                && range.start.as_f64() > 0.4
                && range.end == TimeMus::new(4, 1)
    )));
}

#[test]
fn builder_audio_editor_trims_slice_end_with_alt_bypassing_snap() {
    let region = BuilderAudioEditorRegion;
    let doc = doc_with_audio_clip();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.clip_editor = Some(ClipEditorState::new(id::<Clip>(60)));
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    for (pos, pressed) in [
        (egui::pos2(198.0, 100.0), true),
        (egui::pos2(150.0, 100.0), false),
    ] {
        let _ = context.run(
            egui::RawInput {
                screen_rect: Some(screen),
                events: vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers {
                            alt: true,
                            ..Default::default()
                        },
                    },
                ],
                ..Default::default()
            },
            |ctx| {
                let mut state = CoreUiState {
                    ui: &mut ui_state,
                    doc: &doc,
                    runtime: &runtime,
                    ctx,
                };
                let _ = block_on(region.draw(&mut state, root())).unwrap();
            },
        );
    }
    assert!(
        ui_state
            .intents
            .iter()
            .any(|intent| matches!(intent, notwig_ext_core::UiIntent::SetClipSlices { .. }))
    );
    assert!(
        !ui_state
            .intents
            .iter()
            .any(|intent| matches!(intent, notwig_ext_core::UiIntent::SetClipRange { .. }))
    );
}

fn doc_with_gain_curve() -> ProjectDoc {
    let doc = doc_with_audio_clip();
    apply(
        &doc,
        &Command::new(CommandPayload::SetClipGainCurve {
            clip_id: id::<Clip>(60),
            curve: Some(
                notwig_core::Curve::from_points([
                    notwig_core::CurvePoint::new(TimeMus::new(1, 1), -12.0),
                    notwig_core::CurvePoint::new(TimeMus::new(2, 1), 0.0),
                    notwig_core::CurvePoint::new(TimeMus::new(3, 1), 12.0),
                ])
                .unwrap(),
            ),
        }),
    )
    .unwrap()
    .doc
}

fn gain_curve_editor() -> ClipEditorState {
    let mut editor = ClipEditorState::new(id::<Clip>(60));
    editor.sub_editor = AudioSubEditor::Gain;
    editor
}

#[test]
fn builder_audio_editor_adds_gain_curve_points() {
    let region = BuilderAudioEditorRegion;
    let doc = doc_with_audio_clip();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.clip_editor = Some(gain_curve_editor());
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    let pos = egui::pos2(100.0, 84.0);
    for pressed in [true, false, true, false] {
        let _ = context.run(
            egui::RawInput {
                screen_rect: Some(screen),
                events: vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::default(),
                    },
                ],
                ..Default::default()
            },
            |ctx| {
                let mut state = CoreUiState {
                    ui: &mut ui_state,
                    doc: &doc,
                    runtime: &runtime,
                    ctx,
                };
                let _ = block_on(region.draw(&mut state, root())).unwrap();
            },
        );
    }
    assert!(ui_state.intents.iter().any(|intent| matches!(
        intent,
        notwig_ext_core::UiIntent::SetClipGainCurve {
            clip_id,
            curve: Some(curve)
        } if *clip_id == id::<Clip>(60) && curve.len() == 1
    )));
}

#[test]
fn builder_audio_editor_drags_and_deletes_gain_curve_points() {
    let region = BuilderAudioEditorRegion;
    let doc = doc_with_gain_curve();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.clip_editor = Some(gain_curve_editor());
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    for (pos, pressed) in [
        (egui::pos2(200.0, 100.0), true),
        (egui::pos2(240.0, 80.0), false),
    ] {
        let _ = context.run(
            egui::RawInput {
                screen_rect: Some(screen),
                events: vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::default(),
                    },
                ],
                ..Default::default()
            },
            |ctx| {
                let mut state = CoreUiState {
                    ui: &mut ui_state,
                    doc: &doc,
                    runtime: &runtime,
                    ctx,
                };
                let _ = block_on(region.draw(&mut state, root())).unwrap();
            },
        );
    }
    let moved = ui_state
        .intents
        .iter()
        .find_map(|intent| match intent {
            notwig_ext_core::UiIntent::SetClipGainCurve {
                curve: Some(curve), ..
            } => Some(curve.points()[1]),
            _ => None,
        })
        .expect("gain curve commit");
    assert!(moved.time.as_f64() > 2.0);
    assert!(moved.value > 0.0);

    ui_state.intents.clear();
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![egui::Event::Key {
                key: egui::Key::Delete,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::default(),
            }],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = block_on(region.draw(&mut state, root())).unwrap();
        },
    );
    assert!(ui_state.intents.iter().any(|intent| matches!(
        intent,
        notwig_ext_core::UiIntent::SetClipGainCurve {
            curve: Some(curve), ..
        } if curve.len() == 2
    )));
}

fn command_key_input(key: egui::Key, screen: egui::Rect) -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(screen),
        modifiers: egui::Modifiers {
            command: true,
            ..Default::default()
        },
        events: vec![egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers {
                command: true,
                ..Default::default()
            },
        }],
        ..Default::default()
    }
}

#[test]
fn builder_audio_editor_handles_clipboard_shortcuts() {
    let region = BuilderAudioEditorRegion;
    let doc = doc_with_audio_clip();
    let runtime = RuntimeView::default();
    let context = ctx();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    let slice = SliceId::from_uuid(Uuid::from_u128(3000));
    let mut ui_state = AppUiState::default();
    let mut editor = ClipEditorState::new(id::<Clip>(60));
    editor.select_all([slice]);
    ui_state.clip_editor = Some(editor);

    for key in [egui::Key::C, egui::Key::V] {
        let _ = context.run(command_key_input(key, screen), |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = block_on(region.draw(&mut state, root())).unwrap();
        });
    }
    assert!(ui_state.intents.iter().any(|intent| matches!(
        intent,
        notwig_ext_core::UiIntent::SetClipSlices { slices, .. } if slices.len() == 2
    )));

    ui_state.intents.clear();
    let mut editor = ClipEditorState::new(id::<Clip>(60));
    editor.select_all([slice]);
    ui_state.clip_editor = Some(editor);
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![egui::Event::Key {
                key: egui::Key::Delete,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::default(),
            }],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = block_on(region.draw(&mut state, root())).unwrap();
        },
    );
    assert!(ui_state.intents.iter().any(|intent| matches!(
        intent,
        notwig_ext_core::UiIntent::SetClipSlices { slices, .. } if slices.is_empty()
    )));

    ui_state.intents.clear();
    ui_state.clip_editor = Some(ClipEditorState::new(id::<Clip>(60)));
    let _ = context.run(command_key_input(egui::Key::A, screen), |ctx| {
        let mut state = CoreUiState {
            ui: &mut ui_state,
            doc: &doc,
            runtime: &runtime,
            ctx,
        };
        let _ = block_on(region.draw(&mut state, root())).unwrap();
    });
    assert!(
        ui_state
            .clip_editor
            .as_ref()
            .is_some_and(|editor| editor.selected_contains(slice))
    );
}

#[test]
fn builder_midi_editor_handles_clipboard_shortcuts() {
    let region = BuilderMidiEditorRegion::default();
    let doc = doc_with_clip();
    let runtime = RuntimeView::default();
    let context = ctx();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    let note = notwig_core::NoteId::from_uuid(Uuid::from_u128(9000));
    let mut ui_state = AppUiState::default();
    let mut editor = MidiEditorState::new(id::<Clip>(60));
    editor.select_note(note, false);
    ui_state.midi_editor = Some(editor);

    for key in [egui::Key::C, egui::Key::V] {
        let _ = context.run(command_key_input(key, screen), |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = block_on(region.draw(&mut state, root())).unwrap();
        });
    }
    assert!(ui_state.intents.iter().any(|intent| matches!(
        intent,
        notwig_ext_core::UiIntent::EditMidiNotes { notes, removed, .. }
            if notes.len() == 1 && removed.is_empty()
    )));

    ui_state.intents.clear();
    let mut editor = MidiEditorState::new(id::<Clip>(60));
    editor.select_note(note, false);
    ui_state.midi_editor = Some(editor);
    let _ = context.run(command_key_input(egui::Key::D, screen), |ctx| {
        let mut state = CoreUiState {
            ui: &mut ui_state,
            doc: &doc,
            runtime: &runtime,
            ctx,
        };
        let _ = block_on(region.draw(&mut state, root())).unwrap();
    });
    assert!(ui_state.intents.iter().any(|intent| matches!(
        intent,
        notwig_ext_core::UiIntent::EditMidiNotes { notes, .. } if notes.len() == 1
    )));

    ui_state.intents.clear();
    let mut editor = MidiEditorState::new(id::<Clip>(60));
    editor.select_note(note, false);
    ui_state.midi_editor = Some(editor);
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![egui::Event::Key {
                key: egui::Key::Delete,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::default(),
            }],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = block_on(region.draw(&mut state, root())).unwrap();
        },
    );
    assert!(ui_state.intents.iter().any(|intent| matches!(
        intent,
        notwig_ext_core::UiIntent::EditMidiNotes { removed, .. }
            if removed == &[note]
    )));

    ui_state.intents.clear();
    ui_state.midi_editor = Some(MidiEditorState::new(id::<Clip>(60)));
    let _ = context.run(command_key_input(egui::Key::A, screen), |ctx| {
        let mut state = CoreUiState {
            ui: &mut ui_state,
            doc: &doc,
            runtime: &runtime,
            ctx,
        };
        let _ = block_on(region.draw(&mut state, root())).unwrap();
    });
    assert!(
        ui_state
            .midi_editor
            .as_ref()
            .is_some_and(|editor| editor.selected_contains(note))
    );
}

#[test]
fn builder_midi_editor_nudges_selected_notes_with_arrows() {
    let region = BuilderMidiEditorRegion::default();
    let doc = doc_with_clip();
    let runtime = RuntimeView::default();
    let context = ctx();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    let note = notwig_core::NoteId::from_uuid(Uuid::from_u128(9000));
    let mut ui_state = AppUiState::default();
    let mut editor = MidiEditorState::new(id::<Clip>(60));
    editor.select_note(note, false);
    let grid = ui_state
        .state
        .snap
        .step(editor.viewport.pixels_per_beat, doc.meta.bar_length());
    ui_state.midi_editor = Some(editor);
    let key = |key: egui::Key| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::default(),
    };
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![key(egui::Key::ArrowRight), key(egui::Key::ArrowUp)],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = block_on(region.draw(&mut state, root())).unwrap();
        },
    );
    let moved = ui_state
        .intents
        .iter()
        .find_map(|intent| match intent {
            notwig_ext_core::UiIntent::EditMidiNotes { notes, .. } => notes.first().cloned(),
            _ => None,
        })
        .expect("nudged note");
    assert_eq!(moved.start, grid);
    assert_eq!(moved.pitch, 86);
}

#[test]
fn builder_audio_editor_nudges_selected_gain_points_with_arrows() {
    let region = BuilderAudioEditorRegion;
    let doc = doc_with_gain_curve();
    let runtime = RuntimeView::default();
    let context = ctx();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    let mut ui_state = AppUiState::default();
    let mut editor = gain_curve_editor();
    editor.select_curve_point(1, false);
    let grid = ui_state
        .state
        .snap
        .step(editor.viewport.pixels_per_beat, doc.meta.bar_length());
    ui_state.clip_editor = Some(editor);
    let key = |key: egui::Key| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::default(),
    };
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![key(egui::Key::ArrowRight), key(egui::Key::ArrowUp)],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = block_on(region.draw(&mut state, root())).unwrap();
        },
    );
    let curve = ui_state
        .intents
        .iter()
        .find_map(|intent| match intent {
            notwig_ext_core::UiIntent::SetClipGainCurve {
                curve: Some(curve), ..
            } => Some(curve),
            _ => None,
        })
        .expect("gain curve nudge");
    assert_eq!(curve.points()[1].time, TimeMus::new(2, 1) + grid);
    assert_eq!(curve.points()[1].value, 1.0);
}

#[test]
fn builder_automation_editor_nudges_selected_points_with_arrows() {
    let region = BuilderAutomationEditorRegion;
    let mut ui_state = AppUiState::default();
    let curve = notwig_core::Curve::from_points([
        notwig_core::CurvePoint::new(TimeMus::new(0, 1), 0.1),
        notwig_core::CurvePoint::new(TimeMus::new(2, 1), 0.5),
        notwig_core::CurvePoint::new(TimeMus::new(4, 1), 0.9),
    ])
    .unwrap();
    let mut editor = AutomationEditorState::new(
        notwig_core::AutomationLaneId::from_uuid(Uuid::from_u128(54)),
        curve,
    );
    editor.selected.insert(1);
    ui_state.automation_editor = Some(editor);
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    let key = |key: egui::Key| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::default(),
    };
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![key(egui::Key::ArrowRight), key(egui::Key::ArrowUp)],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = block_on(region.draw(&mut state, root())).unwrap();
        },
    );
    let curve = ui_state
        .intents
        .iter()
        .find_map(|intent| match intent {
            notwig_ext_core::UiIntent::SetAutomationCurve { curve, .. } => Some(curve),
            _ => None,
        })
        .expect("automation nudge");
    assert!(curve.points()[1].time > TimeMus::new(2, 1));
    assert!(curve.points()[1].value > 0.5);
}

#[test]
#[allow(clippy::items_after_statements)]
fn builder_arranger_track_header_has_chrome_and_dims_inactive_tracks() {
    let region = BuilderArrangerRegion::default();
    let track = id::<Track>(2);
    let doc = apply(
        &doc(),
        &Command::new(CommandPayload::CreateTrack {
            id: track,
            chain_id: id::<DeviceChain>(102),
            kind: TrackKind::Audio,
            name: "A very long audio track name".into(),
            parent: None,
            index: None,
            color: Some(notwig_core::Color {
                r: 200,
                g: 30,
                b: 40,
                a: 255,
            }),
        }),
    )
    .unwrap()
    .doc;
    let doc = apply(
        &doc,
        &Command::new(CommandPayload::SetTrackActive {
            id: track,
            active: false,
        }),
    )
    .unwrap()
    .doc;
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, root())).unwrap();
    let scene = ui.scene(vec2(400.0, 300.0));
    let theme = notwig_ui::Theme::default();
    let muted = notwig_ext_core::ui_layout::UiColor::rgb(
        theme.text_muted.r,
        theme.text_muted.g,
        theme.text_muted.b,
    );

    fn labels(
        node: &notwig_ext_core::ui_layout::PlacedNode,
        out: &mut Vec<(String, notwig_ext_core::ui_layout::UiColor)>,
    ) {
        if let notwig_ext_core::ui_layout::PlacedKind::Label { text, style, .. } = &node.kind {
            out.push((text.clone(), style.color));
        }
        for child in &node.children {
            labels(child, out);
        }
    }
    let mut found = Vec::new();
    labels(&scene.root, &mut found);
    assert!(
        found
            .iter()
            .any(|(text, color)| text.ends_with('…') && *color == muted),
        "expected a clipped, dimmed track name: {found:?}"
    );
    assert!(found.iter().any(|(text, _)| text == "audio"));

    fn has_strip(node: &notwig_ext_core::ui_layout::PlacedNode) -> bool {
        if let notwig_ext_core::ui_layout::PlacedKind::Shape {
            shape:
                notwig_ext_core::ui_layout::UiShape::Rect {
                    rect,
                    fill: Some(fill),
                    ..
                },
        } = &node.kind
            && (rect.width() - 4.0).abs() < 0.01
            && fill.r == 200
            && fill.g == 30
            && fill.b == 40
        {
            return true;
        }
        node.children.iter().any(has_strip)
    }
    assert!(has_strip(&scene.root), "expected the track colour strip");
}

#[test]
#[allow(clippy::items_after_statements)]
fn builder_audio_editor_draws_ruler_markers_and_snap_controls() {
    let region = BuilderAudioEditorRegion;
    let mut doc = doc_with_audio_clip();
    doc.transport.loop_range = Some(RangeMus::new(TimeMus::zero(), TimeMus::new(2, 1)).unwrap());
    doc.transport.loop_enabled = true;
    let runtime = RuntimeView {
        playing: true,
        playhead: TimeMus::new(2, 1),
        ..RuntimeView::default()
    };
    let context = ctx();
    let mut ui_state = AppUiState::default();
    let mut editor = ClipEditorState::new(id::<Clip>(60));
    editor.select_bar(RangeMus::new(TimeMus::new(1, 1), TimeMus::new(3, 1)).unwrap());
    ui_state.clip_editor = Some(editor);
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, root())).unwrap();
    let scene = ui.scene(vec2(400.0, 300.0));
    let mut labels = Vec::new();
    fn collect(node: &notwig_ext_core::ui_layout::PlacedNode, labels: &mut Vec<String>) {
        if let notwig_ext_core::ui_layout::PlacedKind::Label { text, .. } = &node.kind {
            labels.push(text.clone());
        }
        for child in &node.children {
            collect(child, labels);
        }
    }
    collect(&scene.root, &mut labels);
    assert!(labels.iter().any(|label| label == "Snap"));
    assert!(find_placed_button(&scene.root, "◀").is_some());
    assert!(find_placed_button(&scene.root, "▶").is_some());
    assert!(labels.iter().any(|label| label == "1"));
    assert!(labels.iter().any(|label| label == "2"));

    let theme = notwig_ui::Theme::default();
    fn has_playhead(
        node: &notwig_ext_core::ui_layout::PlacedNode,
        color: notwig_ext_core::ui_layout::UiColor,
    ) -> bool {
        if let notwig_ext_core::ui_layout::PlacedKind::Shape {
            shape:
                notwig_ext_core::ui_layout::UiShape::Line {
                    color: line, width, ..
                },
        } = &node.kind
            && line.r == color.r
            && line.g == color.g
            && line.b == color.b
            && (*width - 2.0).abs() < 0.01
        {
            return true;
        }
        node.children.iter().any(|child| has_playhead(child, color))
    }
    assert!(
        has_playhead(&scene.root, theme.playhead),
        "expected a playhead marker"
    );

    let scroll = find_placed_button(&scene.root, "▶").expect("scroll button");
    let old_start = ui_state
        .clip_editor
        .as_ref()
        .map_or(TimeMus::zero(), |editor| editor.viewport.start);
    let input = UiInput {
        pointer_pos: Some(scroll.center()),
        pointer_pressed: true,
        ..Default::default()
    };
    let ui = UiBuilder::new(
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0)),
        input,
    );
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let _ = block_on(region.draw(&mut state, ui)).unwrap();
    assert!(
        ui_state
            .clip_editor
            .as_ref()
            .is_some_and(|editor| editor.viewport.start > old_start)
    );
}

#[test]
#[allow(clippy::items_after_statements)]
fn builder_midi_editor_draws_ruler_keyboard_and_controls() {
    let region = BuilderMidiEditorRegion::default();
    let mut doc = doc_with_clip();
    doc.transport.loop_range = Some(RangeMus::new(TimeMus::zero(), TimeMus::new(2, 1)).unwrap());
    doc.transport.loop_enabled = true;
    let runtime = RuntimeView {
        playing: true,
        playhead: TimeMus::new(2, 1),
        ..RuntimeView::default()
    };
    let context = ctx();
    let mut ui_state = AppUiState::default();
    let mut editor = MidiEditorState::new(id::<Clip>(60));
    editor.select_time(RangeMus::new(TimeMus::new(1, 1), TimeMus::new(3, 1)).unwrap());
    ui_state.midi_editor = Some(editor);
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, root())).unwrap();
    let scene = ui.scene(vec2(400.0, 300.0));
    let mut labels = Vec::new();
    fn collect(node: &notwig_ext_core::ui_layout::PlacedNode, labels: &mut Vec<String>) {
        if let notwig_ext_core::ui_layout::PlacedKind::Label { text, .. } = &node.kind {
            labels.push(text.clone());
        }
        for child in &node.children {
            collect(child, labels);
        }
    }
    collect(&scene.root, &mut labels);
    assert!(labels.iter().any(|label| label == "SNAP"));
    assert!(labels.iter().any(|label| label == "◀"));
    assert!(labels.iter().any(|label| label == "▶"));
    assert!(labels.iter().any(|label| label == "1"));
    assert!(labels.iter().any(|label| label == "2"));

    let theme = notwig_ui::Theme::default();
    fn has_keyboard_key(
        node: &notwig_ext_core::ui_layout::PlacedNode,
        theme: notwig_ui::Theme,
    ) -> bool {
        if let notwig_ext_core::ui_layout::PlacedKind::Shape {
            shape:
                notwig_ext_core::ui_layout::UiShape::Rect {
                    rect,
                    fill: Some(fill),
                    ..
                },
        } = &node.kind
            && (rect.width() - 16.0).abs() < 0.01
            && (rect.height() - 12.0).abs() < 0.01
            && fill.r == theme.panel_light.r
            && fill.g == theme.panel_light.g
            && fill.b == theme.panel_light.b
        {
            return true;
        }
        node.children
            .iter()
            .any(|child| has_keyboard_key(child, theme))
    }
    assert!(has_keyboard_key(&scene.root, theme), "expected piano keys");
    fn has_playhead(
        node: &notwig_ext_core::ui_layout::PlacedNode,
        color: notwig_ext_core::ui_layout::UiColor,
    ) -> bool {
        if let notwig_ext_core::ui_layout::PlacedKind::Shape {
            shape:
                notwig_ext_core::ui_layout::UiShape::Line {
                    color: line, width, ..
                },
        } = &node.kind
            && line.r == color.r
            && line.g == color.g
            && line.b == color.b
            && (*width - 2.0).abs() < 0.01
        {
            return true;
        }
        node.children.iter().any(|child| has_playhead(child, color))
    }
    assert!(has_playhead(&scene.root, theme.playhead));

    let scroll = find_placed_label(&scene.root, "▶").expect("scroll button");
    let old_start = ui_state
        .midi_editor
        .as_ref()
        .map_or(TimeMus::zero(), |editor| editor.viewport.start);
    let input = UiInput {
        pointer_pos: Some(scroll.center()),
        pointer_pressed: true,
        ..Default::default()
    };
    let ui = UiBuilder::new(
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0)),
        input,
    );
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let _ = block_on(region.draw(&mut state, ui)).unwrap();
    assert!(
        ui_state
            .midi_editor
            .as_ref()
            .is_some_and(|editor| editor.viewport.start > old_start)
    );
}

#[test]
#[allow(clippy::items_after_statements)]
fn builder_shell_bars_have_brand_borders_and_tooltips() {
    let shell = BuilderShellRegion::with_regions(
        Arc::new(BuilderSidebarRegion),
        Arc::new(BuilderArrangerRegion::default()),
        Arc::new(BuilderAudioEditorRegion),
        Arc::new(BuilderMidiEditorRegion::default()),
        Arc::new(BuilderDeviceEditorRegion),
        Arc::new(BuilderAutomationEditorRegion),
    );
    let mut ui_state = AppUiState::default();
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(shell.draw(&mut state, root())).unwrap();
    let scene = ui.scene(vec2(400.0, 300.0));
    let mut labels = Vec::new();
    fn collect(node: &notwig_ext_core::ui_layout::PlacedNode, labels: &mut Vec<String>) {
        if let notwig_ext_core::ui_layout::PlacedKind::Label { text, .. } = &node.kind {
            labels.push(text.clone());
        }
        for child in &node.children {
            collect(child, labels);
        }
    }
    collect(&scene.root, &mut labels);
    assert!(labels.iter().any(|label| label == "NOTWIG"));
    assert!(find_placed_button(&scene.root, "CPU 0%").is_some());

    let theme = notwig_ui::Theme::default();
    fn count_bars(
        node: &notwig_ext_core::ui_layout::PlacedNode,
        theme: notwig_ui::Theme,
        wide: &mut usize,
        vertical: &mut usize,
    ) {
        if let notwig_ext_core::ui_layout::PlacedKind::Shape {
            shape:
                notwig_ext_core::ui_layout::UiShape::Rect {
                    rect,
                    fill: Some(fill),
                    ..
                },
        } = &node.kind
            && fill.r == theme.grid_strong.r
            && fill.g == theme.grid_strong.g
            && fill.b == theme.grid_strong.b
            && (rect.height() - 1.0).abs() < 0.01
            && rect.width() > 100.0
        {
            *wide += 1;
        }
        if let notwig_ext_core::ui_layout::PlacedKind::Shape {
            shape:
                notwig_ext_core::ui_layout::UiShape::Rect {
                    rect,
                    fill: Some(fill),
                    ..
                },
        } = &node.kind
            && fill.r == theme.grid.r
            && fill.g == theme.grid.g
            && fill.b == theme.grid.b
            && (rect.width() - 1.0).abs() < 0.01
            && (rect.height() - 24.0).abs() < 0.01
        {
            *vertical += 1;
        }
        for child in &node.children {
            count_bars(child, theme, wide, vertical);
        }
    }
    let mut wide = 0;
    let mut vertical = 0;
    count_bars(&scene.root, theme, &mut wide, &mut vertical);
    assert!(wide >= 1, "expected the app-bar bottom border");
    assert!(vertical >= 2, "expected status-bar separators");

    let input = UiInput {
        pointer_pos: Some(egui::pos2(208.0, 14.0)),
        ..Default::default()
    };
    let ui = UiBuilder::new(
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0)),
        input,
    );
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(shell.draw(&mut state, ui)).unwrap();
    let scene = ui.scene(vec2(400.0, 300.0));
    let tooltip = find_placed_label(&scene.root, "Close project");
    assert!(tooltip.is_some(), "expected the close-button tooltip");
}

#[test]
#[allow(clippy::items_after_statements)]
fn builder_sidebar_collapses_scrolls_and_shows_the_collapse_tooltip() {
    let shell = BuilderShellRegion::with_regions(
        Arc::new(BuilderSidebarRegion),
        Arc::new(BuilderArrangerRegion::default()),
        Arc::new(BuilderAudioEditorRegion),
        Arc::new(BuilderMidiEditorRegion::default()),
        Arc::new(BuilderDeviceEditorRegion),
        Arc::new(BuilderAutomationEditorRegion),
    );
    let mut ui_state = AppUiState::default();
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(shell.draw(&mut state, root())).unwrap();
    let scene = ui.scene(vec2(400.0, 300.0));
    let empty_text = "No selection. Click a track, clip, or device.";
    assert!(find_placed_label(&scene.root, empty_text).is_some());
    fn has_scroll(node: &notwig_ext_core::ui_layout::PlacedNode) -> bool {
        if let notwig_ext_core::ui_layout::PlacedKind::Scroll { .. } = &node.kind {
            return true;
        }
        node.children.iter().any(has_scroll)
    }
    assert!(has_scroll(&scene.root), "expected a sidebar scroll area");

    let input = UiInput {
        pointer_pos: Some(egui::pos2(253.0, 200.0)),
        ..Default::default()
    };
    let ui = UiBuilder::new(
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0)),
        input,
    );
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(shell.draw(&mut state, ui)).unwrap();
    let scene = ui.scene(vec2(400.0, 300.0));
    assert!(find_placed_label(&scene.root, "Drag left to collapse").is_some());

    ui_state.show_info = false;
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(shell.draw(&mut state, root())).unwrap();
    let scene = ui.scene(vec2(400.0, 300.0));
    assert!(find_placed_label(&scene.root, empty_text).is_none());
    assert!(!has_scroll(&scene.root));
}

#[test]
fn builder_arranger_resizes_header_and_scrolls_timeline() {
    let region = BuilderArrangerRegion::default();
    let doc = doc_with_clip();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    for (pos, pressed) in [
        (egui::pos2(230.0, 100.0), true),
        (egui::pos2(300.0, 100.0), false),
    ] {
        let _ = context.run(
            egui::RawInput {
                screen_rect: Some(screen),
                events: vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::default(),
                    },
                ],
                ..Default::default()
            },
            |ctx| {
                let mut state = CoreUiState {
                    ui: &mut ui_state,
                    doc: &doc,
                    runtime: &runtime,
                    ctx,
                };
                let _ = block_on(region.draw(&mut state, root())).unwrap();
            },
        );
    }
    assert!(
        ui_state.arranger_header_width > 250.0,
        "header width was {}",
        ui_state.arranger_header_width
    );

    let pos = egui::pos2(350.0, 293.0);
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::default(),
                },
            ],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = block_on(region.draw(&mut state, root())).unwrap();
        },
    );
    assert!(
        ui_state.state.viewport.start > TimeMus::zero(),
        "scroll start was {}",
        ui_state.state.viewport.start.as_f64()
    );
}

#[test]
fn builder_arranger_drags_tracks_to_reorder() {
    let region = BuilderArrangerRegion::default();
    let mut doc = doc();
    for (index, track) in [2u128, 3, 4].into_iter().enumerate() {
        doc = apply(
            &doc,
            &Command::new(CommandPayload::CreateTrack {
                id: id::<Track>(track),
                chain_id: id::<DeviceChain>(102 + index as u128),
                kind: TrackKind::Audio,
                name: format!("Track {track}"),
                parent: None,
                index: None,
                color: None,
            }),
        )
        .unwrap()
        .doc;
    }
    let order = doc.track_order.depth_first();
    let movable = order
        .iter()
        .filter(|id| {
            doc.tracks
                .get(id)
                .is_some_and(|track| track.kind != TrackKind::Master)
        })
        .enumerate()
        .map(|(index, id)| (index, *id))
        .collect::<Vec<_>>();
    let (first_index, first_track) = movable[0];
    let (second_index, _) = movable[1];
    let start = egui::pos2(50.0, 38.0 + first_index as f32 * 64.0 + 10.0);
    let end = egui::pos2(50.0, 38.0 + second_index as f32 * 64.0 + 50.0);
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    let frames = [
        vec![
            egui::Event::PointerMoved(start),
            egui::Event::PointerButton {
                pos: start,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::default(),
            },
        ],
        vec![egui::Event::PointerMoved(end)],
        vec![egui::Event::PointerButton {
            pos: end,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::default(),
        }],
    ];
    for events in frames {
        let _ = context.run(
            egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            },
            |ctx| {
                let mut state = CoreUiState {
                    ui: &mut ui_state,
                    doc: &doc,
                    runtime: &runtime,
                    ctx,
                };
                let _ = block_on(region.draw(&mut state, root())).unwrap();
            },
        );
    }
    assert!(ui_state.intents.iter().any(|intent| matches!(
        intent,
        notwig_ext_core::UiIntent::MoveTrack { id, parent: None, .. } if *id == first_track
    )));
}

#[test]
#[allow(clippy::items_after_statements)]
fn builder_arranger_nested_tree_indents_collapses_and_draws_parent_strips() {
    let region = BuilderArrangerRegion::default();
    let group = id::<Track>(2);
    let child_a = id::<Track>(3);
    let child_b = id::<Track>(4);
    let mut doc = apply(
        &doc(),
        &Command::new(CommandPayload::CreateTrack {
            id: group,
            chain_id: id::<DeviceChain>(102),
            kind: TrackKind::Group,
            name: "Group".into(),
            parent: None,
            index: None,
            color: Some(notwig_core::Color {
                r: 90,
                g: 160,
                b: 210,
                a: 255,
            }),
        }),
    )
    .unwrap()
    .doc;
    for (id_value, name) in [(child_a, "Child A"), (child_b, "Child B")] {
        doc = apply(
            &doc,
            &Command::new(CommandPayload::CreateTrack {
                id: id_value,
                chain_id: id::<DeviceChain>(id_value.as_uuid().as_u128()),
                kind: TrackKind::Audio,
                name: name.into(),
                parent: Some(group),
                index: None,
                color: None,
            }),
        )
        .unwrap()
        .doc;
    }
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, root())).unwrap();
    let scene = ui.scene(vec2(400.0, 300.0));
    let group_rect = find_placed_label(&scene.root, "Group").expect("group");
    let child_rect = find_placed_label(&scene.root, "Child A").expect("child");
    assert!(child_rect.left() > group_rect.left());
    fn has_parent_strip(node: &notwig_ext_core::ui_layout::PlacedNode) -> bool {
        if let notwig_ext_core::ui_layout::PlacedKind::Shape {
            shape:
                notwig_ext_core::ui_layout::UiShape::Rect {
                    rect,
                    fill: Some(fill),
                    ..
                },
        } = &node.kind
            && (rect.width() - 2.0).abs() < 0.01
            && fill.r == 90
            && fill.g == 160
            && fill.b == 210
        {
            return true;
        }
        node.children.iter().any(has_parent_strip)
    }
    assert!(has_parent_strip(&scene.root));

    let twisty = find_placed_label(&scene.root, "▾").expect("expanded twisty");
    let input = UiInput {
        pointer_pos: Some(twisty.center()),
        pointer_pressed: true,
        ..Default::default()
    };
    let ui = UiBuilder::new(
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0)),
        input,
    );
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let _ = block_on(region.draw(&mut state, ui)).unwrap();
    assert!(ui_state.collapsed_tracks.contains(&group));

    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, root())).unwrap();
    let scene = ui.scene(vec2(400.0, 300.0));
    assert!(find_placed_label(&scene.root, "Child A").is_none());
    assert!(find_placed_label(&scene.root, "Child B").is_none());
    assert!(find_placed_label(&scene.root, "▸").is_some());
}

#[test]
#[allow(clippy::items_after_statements)]
fn builder_sidebar_track_mixer_has_fader_meters_and_toggles() {
    let region = BuilderSidebarRegion;
    let doc = doc_with_clip();
    let track = id::<Track>(2);
    let mut runtime = RuntimeView::default();
    runtime.meters.insert(
        track,
        notwig_ext_core::MeterValues {
            peak_l: 0.8,
            peak_r: 1.0,
            rms_l: 0.3,
            rms_r: 0.4,
        },
    );
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.state.selection.select_track(track, false);
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, root())).unwrap();
    let scene = ui.scene(vec2(400.0, 300.0));
    let mut labels = Vec::new();
    fn collect(node: &notwig_ext_core::ui_layout::PlacedNode, labels: &mut Vec<String>) {
        if let notwig_ext_core::ui_layout::PlacedKind::Label { text, .. } = &node.kind {
            labels.push(text.clone());
        }
        for child in &node.children {
            collect(child, labels);
        }
    }
    collect(&scene.root, &mut labels);
    assert!(labels.iter().any(|label| label == "Mixer"));
    assert!(labels.iter().any(|label| label == "M"));
    assert!(labels.iter().any(|label| label == "S"));
    assert!(labels.iter().any(|label| label == "CLIP"));
    assert!(labels.iter().any(|label| label.starts_with("Peak ")));

    let mute = find_placed_label(&scene.root, "M").expect("mute toggle");
    let input = UiInput {
        pointer_pos: Some(mute.center()),
        pointer_pressed: true,
        ..Default::default()
    };
    let ui = UiBuilder::new(
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0)),
        input,
    );
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let _ = block_on(region.draw(&mut state, ui)).unwrap();
    assert!(ui_state.intents.iter().any(|intent| matches!(
        intent,
        notwig_ext_core::UiIntent::SetTrackMixer {
            mute: Some(true),
            ..
        }
    )));
}

#[test]
#[allow(clippy::items_after_statements)]
fn builder_sidebar_clip_info_has_mute_fields_colors_and_metadata() {
    let region = BuilderSidebarRegion;
    let doc = doc_with_audio_clip();
    let track = id::<Track>(2);
    let clip = id::<Clip>(60);
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.state.selection.select_clip(clip, track, false);
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, root())).unwrap();
    let scene = ui.scene(vec2(400.0, 300.0));
    let mut labels = Vec::new();
    fn collect(node: &notwig_ext_core::ui_layout::PlacedNode, labels: &mut Vec<String>) {
        if let notwig_ext_core::ui_layout::PlacedKind::Label { text, .. } = &node.kind {
            labels.push(text.clone());
        }
        for child in &node.children {
            collect(child, labels);
        }
    }
    collect(&scene.root, &mut labels);
    assert!(labels.iter().any(|label| label == "AUDIO CLIP"));
    fn has_hint(node: &notwig_ext_core::ui_layout::PlacedNode, text: &str) -> bool {
        if let notwig_ext_core::ui_layout::PlacedKind::TextEdit {
            hint: Some(hint), ..
        } = &node.kind
            && hint == text
        {
            return true;
        }
        node.children.iter().any(|child| has_hint(child, text))
    }
    assert!(has_hint(&scene.root, "Clip name"));
    assert!(labels.iter().any(|label| label.starts_with("Start ")));
    assert!(labels.iter().any(|label| label.starts_with("Source ")));

    let mute = find_placed_label(&scene.root, "M").expect("mute chip");
    let input = UiInput {
        pointer_pos: Some(mute.center()),
        pointer_pressed: true,
        ..Default::default()
    };
    let ui = UiBuilder::new(
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0)),
        input,
    );
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let _ = block_on(region.draw(&mut state, ui)).unwrap();
    assert!(ui_state.intents.iter().any(|intent| matches!(
        intent,
        notwig_ext_core::UiIntent::SetClipMuted { muted: true, .. }
    )));

    ui_state.intents.clear();
    fn swatch(node: &notwig_ext_core::ui_layout::PlacedNode) -> Option<egui::Rect> {
        if let notwig_ext_core::ui_layout::PlacedKind::Shape {
            shape:
                notwig_ext_core::ui_layout::UiShape::Rect {
                    rect,
                    fill: Some(fill),
                    ..
                },
        } = &node.kind
            && (rect.width() - 18.0).abs() < 0.01
            && (rect.height() - 18.0).abs() < 0.01
            && fill.r == 198
            && fill.g == 158
            && fill.b == 66
        {
            return Some(node.rect);
        }
        node.children.iter().find_map(swatch)
    }
    let swatch = swatch(&scene.root).expect("clip colour swatch");
    let input = UiInput {
        pointer_pos: Some(swatch.center()),
        pointer_pressed: true,
        ..Default::default()
    };
    let ui = UiBuilder::new(
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0)),
        input,
    );
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let _ = block_on(region.draw(&mut state, ui)).unwrap();
    assert!(ui_state.intents.iter().any(|intent| matches!(
        intent,
        notwig_ext_core::UiIntent::SetClipColor { color: Some(_), .. }
    )));
}

#[test]
#[allow(clippy::items_after_statements)]
fn builder_sidebar_device_info_shows_parameters_eq_bands_and_spectrum() {
    let region = BuilderSidebarRegion;
    let track = id::<Track>(2);
    let chain = id::<DeviceChain>(102);
    let tool = id::<notwig_core::ids::Device>(301);
    let eq = id::<notwig_core::ids::Device>(302);
    let mut doc = doc_with_clip();
    for (device, type_id, name) in [
        (tool, notwig_core::dsp::stock::TOOL_TYPE_ID, "Tool"),
        (eq, notwig_core::dsp::stock::EQ_TYPE_ID, "EQ"),
    ] {
        doc = apply(
            &doc,
            &Command::new(CommandPayload::InsertDevice {
                id: device,
                type_id: type_id.to_owned(),
                version: None,
                kind: notwig_core::DeviceKind::AudioFx,
                target_chain: chain,
                index: None,
                child_chain_ids: Vec::new(),
                name: Some(name.to_owned()),
            }),
        )
        .unwrap()
        .doc;
    }
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.state.selection.select_device(tool, track, false);
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, root())).unwrap();
    let scene = ui.scene(vec2(400.0, 300.0));
    let mut labels = Vec::new();
    fn collect(node: &notwig_ext_core::ui_layout::PlacedNode, labels: &mut Vec<String>) {
        if let notwig_ext_core::ui_layout::PlacedKind::Label { text, .. } = &node.kind {
            labels.push(text.clone());
        }
        for child in &node.children {
            collect(child, labels);
        }
    }
    collect(&scene.root, &mut labels);
    assert!(labels.iter().any(|label| label == "Enabled"));
    assert!(labels.iter().any(|label| label == "Parameters"));
    assert!(labels.iter().any(|label| label == "Pan"));

    ui_state.state.selection.select_device(eq, track, false);
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, root())).unwrap();
    let scene = ui.scene(vec2(400.0, 300.0));
    let band = find_placed_label(&scene.root, "B1 · T0 · OFF").expect("band card");
    let input = UiInput {
        pointer_pos: Some(band.center()),
        pointer_pressed: true,
        ..Default::default()
    };
    let ui = UiBuilder::new(
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0)),
        input,
    );
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let _ = block_on(region.draw(&mut state, ui)).unwrap();
    assert!(ui_state.intents.iter().any(|intent| matches!(
        intent,
        notwig_ext_core::UiIntent::SetParam {
            value: notwig_core::ParamValue::Bool(true),
            ..
        }
    )));
    assert!(!ui_state.analyzer_open);

    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, root())).unwrap();
    let scene = ui.scene(vec2(400.0, 300.0));
    let spectrum = find_placed_button(&scene.root, "Spectrum Analyzer ▸").expect("spectrum");
    let input = UiInput {
        pointer_pos: Some(spectrum.center()),
        pointer_pressed: true,
        ..Default::default()
    };
    let ui = UiBuilder::new(
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0)),
        input,
    );
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let _ = block_on(region.draw(&mut state, ui)).unwrap();
    assert!(ui_state.analyzer_open);
}

#[test]
#[allow(clippy::items_after_statements)]
fn builder_settings_window_scrolls_and_closes() {
    let shell = BuilderShellRegion::with_regions(
        Arc::new(BuilderSidebarRegion),
        Arc::new(BuilderArrangerRegion::default()),
        Arc::new(BuilderAudioEditorRegion),
        Arc::new(BuilderMidiEditorRegion::default()),
        Arc::new(BuilderDeviceEditorRegion),
        Arc::new(BuilderAutomationEditorRegion),
    );
    let mut ui_state = AppUiState::default();
    ui_state.settings_open = true;
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0));
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let ui = block_on(shell.draw(&mut state, root())).unwrap();
            let scene = ui.scene(egui::vec2(1280.0, 800.0));
            assert!(find_placed_label(&scene.root, "Settings").is_some());
            fn has_scroll(node: &notwig_ext_core::ui_layout::PlacedNode) -> bool {
                if let notwig_ext_core::ui_layout::PlacedKind::Scroll { .. } = &node.kind {
                    return true;
                }
                node.children.iter().any(has_scroll)
            }
            assert!(has_scroll(&scene.root));
        },
    );
    assert!(ui_state.settings_open);

    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::default(),
            }],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = block_on(shell.draw(&mut state, root())).unwrap();
        },
    );
    assert!(!ui_state.settings_open);

    ui_state.settings_open = true;
    let mut close_rect = None;
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let ui = block_on(shell.draw(&mut state, root())).unwrap();
            let scene = ui.scene(egui::vec2(1280.0, 800.0));
            close_rect = find_placed_label(&scene.root, "×");
        },
    );
    let close = close_rect.expect("settings close button");
    let input = UiInput {
        pointer_pos: Some(close.center()),
        pointer_pressed: true,
        ..Default::default()
    };
    let ui = UiBuilder::new(
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0)),
        input,
    );
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let _ = block_on(shell.draw(&mut state, ui)).unwrap();
    assert!(!ui_state.settings_open);
}

#[test]
#[allow(clippy::items_after_statements)]
fn builder_shell_overlays_show_progress_and_retry_actions() {
    let shell = BuilderShellRegion::with_regions(
        Arc::new(BuilderSidebarRegion),
        Arc::new(BuilderArrangerRegion::default()),
        Arc::new(BuilderAudioEditorRegion),
        Arc::new(BuilderMidiEditorRegion::default()),
        Arc::new(BuilderDeviceEditorRegion),
        Arc::new(BuilderAutomationEditorRegion),
    );
    let runtime = RuntimeView {
        engine_crashed: true,
        audio_device_lost: true,
        audio_device_lost_message: Some("Device gone".into()),
        ..RuntimeView::default()
    };
    let doc = doc();
    let context = ctx();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0));
    let mut ui_state = AppUiState::default();
    ui_state.render_progress = Some(0.5);
    ui_state.state.notify_persistent_progress(
        notwig_ext_core::NotificationKind::Info,
        "Importing",
        0.4,
        "import",
    );
    ui_state.state.notify_persistent_indeterminate(
        notwig_ext_core::NotificationKind::Warning,
        "Scanning",
        "scan",
    );
    ui_state
        .state
        .notify_persistent(notwig_ext_core::NotificationKind::Error, "Boom");
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let ui = block_on(shell.draw(&mut state, root())).unwrap();
            let scene = ui.scene(egui::vec2(1280.0, 800.0));
            let mut labels = Vec::new();
            fn collect(node: &notwig_ext_core::ui_layout::PlacedNode, labels: &mut Vec<String>) {
                if let notwig_ext_core::ui_layout::PlacedKind::Label { text, .. } = &node.kind {
                    labels.push(text.clone());
                }
                for child in &node.children {
                    collect(child, labels);
                }
            }
            collect(&scene.root, &mut labels);
            for expected in [
                "Importing",
                "Scanning",
                "Boom",
                "Rendering mixdown · 50%",
                "The audio engine crashed. Playback is stopped to protect the app.",
                "Device gone",
                "Playback is paused. Reconnect the device or choose another output in Audio Settings.",
            ] {
                assert!(labels.iter().any(|label| label == expected), "missing {expected}");
            }
            let render = find_placed_label(&scene.root, "Rendering mixdown · 50%").unwrap();
            assert!(render.right() <= screen.right());
            assert!(render.right() > screen.right() - 300.0);
        },
    );

    let mut retry = None;
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let ui = block_on(shell.draw(&mut state, root())).unwrap();
            let scene = ui.scene(egui::vec2(1280.0, 800.0));
            retry = find_placed_button(&scene.root, "Retry now");
        },
    );
    let retry = retry.expect("retry button");
    let input = UiInput {
        pointer_pos: Some(retry.center()),
        pointer_pressed: true,
        ..Default::default()
    };
    let ui = UiBuilder::new(
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0)),
        input,
    );
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let _ = block_on(shell.draw(&mut state, ui)).unwrap();
    assert!(
        ui_state
            .intents
            .iter()
            .any(|intent| matches!(intent, notwig_ext_core::UiIntent::RestartAudioEngine))
    );
}

#[test]
#[allow(clippy::items_after_statements)]
fn builder_render_and_dsp_windows_have_chrome_and_escape() {
    let shell = BuilderShellRegion::with_regions(
        Arc::new(BuilderSidebarRegion),
        Arc::new(BuilderArrangerRegion::default()),
        Arc::new(BuilderAudioEditorRegion),
        Arc::new(BuilderMidiEditorRegion::default()),
        Arc::new(BuilderDeviceEditorRegion),
        Arc::new(BuilderAutomationEditorRegion),
    );
    let mut ui_state = AppUiState::default();
    ui_state.render_open = true;
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0));
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(shell.draw(&mut state, root())).unwrap();
    let scene = ui.scene(egui::vec2(1280.0, 800.0));
    assert!(find_placed_label(&scene.root, "Start").is_some());
    assert!(find_placed_label(&scene.root, "End").is_some());
    assert!(find_placed_button(&scene.root, "WAV").is_some());
    assert!(find_placed_button(&scene.root, "16-bit").is_some());

    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::default(),
            }],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = block_on(shell.draw(&mut state, root())).unwrap();
        },
    );
    assert!(!ui_state.render_open);

    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            ..Default::default()
        },
        |_| {},
    );
    ui_state.dsp_open = true;
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(shell.draw(&mut state, root())).unwrap();
    let scene = ui.scene(egui::vec2(1280.0, 800.0));
    assert!(find_placed_label(&scene.root, "Block").is_some());
    assert!(find_placed_label(&scene.root, "Load (AVG)").is_some());
    assert!(find_placed_label(&scene.root, "Timing").is_some());

    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::default(),
            }],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = block_on(shell.draw(&mut state, root())).unwrap();
        },
    );
    assert!(!ui_state.dsp_open);
}

#[test]
#[allow(clippy::items_after_statements)]
fn builder_sidebar_track_input_and_device_selection() {
    let region = BuilderSidebarRegion;
    let track = id::<Track>(2);
    let chain = id::<DeviceChain>(102);
    let tool = id::<notwig_core::ids::Device>(301);
    let eq = id::<notwig_core::ids::Device>(302);
    let mut doc = doc_with_clip();
    for (device, type_id, name) in [
        (tool, notwig_core::dsp::stock::TOOL_TYPE_ID, "Tool"),
        (eq, notwig_core::dsp::stock::EQ_TYPE_ID, "EQ"),
    ] {
        doc = apply(
            &doc,
            &Command::new(CommandPayload::InsertDevice {
                id: device,
                type_id: type_id.to_owned(),
                version: None,
                kind: notwig_core::DeviceKind::AudioFx,
                target_chain: chain,
                index: None,
                child_chain_ids: Vec::new(),
                name: Some(name.to_owned()),
            }),
        )
        .unwrap()
        .doc;
    }
    let mut runtime = RuntimeView::default();
    runtime
        .audio_settings
        .current
        .channels
        .push(notwig_ext_core::runtime::AudioChannelConfig {
            id: "input-1".into(),
            name: "Mic 1".into(),
            direction: notwig_ext_core::runtime::AudioChannelDirection::Input,
            format: notwig_ext_core::runtime::AudioChannelFormat::Stereo,
            driver: "alsa".into(),
            device: "interface".into(),
            left_channel: 0,
            right_channel: Some(1),
        });
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.state.selection.select_track(track, false);
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, root())).unwrap();
    let scene = ui.scene(vec2(400.0, 300.0));
    assert!(find_placed_label(&scene.root, "● Tool").is_some());
    assert!(find_placed_label(&scene.root, "● EQ").is_some());

    let input = find_placed_button(&scene.root, "Mic 1 · Stereo").expect("input selector");
    let ui_input = UiInput {
        pointer_pos: Some(input.center()),
        pointer_pressed: true,
        ..Default::default()
    };
    let ui = UiBuilder::new(
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0)),
        ui_input,
    );
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let _ = block_on(region.draw(&mut state, ui)).unwrap();
    assert!(ui_state.intents.iter().any(|intent| matches!(
        intent,
        notwig_ext_core::UiIntent::SetTrackInput { input: Some(_), .. }
    )));

    ui_state.state.selection.select_device(tool, track, false);
    ui_state.state.selection.devices.clear();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, root())).unwrap();
    let scene = ui.scene(vec2(400.0, 300.0));
    let eq_row = find_placed_label(&scene.root, "● EQ").expect("EQ row");
    let ui_input = UiInput {
        pointer_pos: Some(eq_row.center()),
        pointer_pressed: true,
        shift: true,
        ..Default::default()
    };
    let ui = UiBuilder::new(
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0)),
        ui_input,
    );
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let _ = block_on(region.draw(&mut state, ui)).unwrap();
    assert!(ui_state.state.selection.devices.contains(&eq));

    ui_state.intents.clear();
    ui_state.state.selection.select_device(tool, track, false);
    ui_state.state.selection.select_device(eq, track, true);
    assert_eq!(ui_state.state.selection.devices.len(), 2);
    assert_eq!(ui_state.state.selection.primary_device(), Some(eq));
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, root())).unwrap();
    let scene = ui.scene(vec2(400.0, 300.0));
    let tool_button = find_placed_button(&scene.root, "Tool").expect("Tool selector");
    let ui_input = UiInput {
        pointer_pos: Some(tool_button.center()),
        pointer_pressed: true,
        ..Default::default()
    };
    let ui = UiBuilder::new(
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0)),
        ui_input,
    );
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let _ = block_on(region.draw(&mut state, ui)).unwrap();
    assert_eq!(ui_state.state.selection.primary_device(), Some(tool));
    assert!(!ui_state.state.selection.devices.contains(&eq));
}

#[test]
#[allow(clippy::items_after_statements)]
fn builder_sidebar_track_heading_power_and_comment() {
    let region = BuilderSidebarRegion;
    let track = id::<Track>(2);
    let doc = doc_with_clip();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.state.selection.select_track(track, false);
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(
        &mut state,
        UiBuilder::new(
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 500.0)),
            UiInput::default(),
        ),
    ))
    .unwrap();
    let scene = ui.scene(vec2(400.0, 500.0));
    assert!(find_placed_label(&scene.root, "INSTRUMENT TRACK").is_some());
    fn find_hint(node: &notwig_ext_core::ui_layout::PlacedNode, hint: &str) -> bool {
        if let notwig_ext_core::ui_layout::PlacedKind::TextEdit {
            hint: Some(node_hint),
            multiline,
            rows,
            ..
        } = &node.kind
            && node_hint == hint
            && *multiline
            && *rows == 4
        {
            return true;
        }
        node.children.iter().any(|child| find_hint(child, hint))
    }
    assert!(find_hint(&scene.root, "Add a note for this track"));
    let power = find_placed_button(&scene.root, "⏻").expect("power icon");

    let ui_input = UiInput {
        pointer_pos: Some(power.center()),
        pointer_pressed: true,
        ..Default::default()
    };
    let ui = UiBuilder::new(
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 500.0)),
        ui_input,
    );
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let _ = block_on(region.draw(&mut state, ui)).unwrap();
    assert!(ui_state.intents.iter().any(|intent| matches!(
        intent,
        notwig_ext_core::UiIntent::SetTrackActive { active: false, .. }
    )));
}

#[test]
fn builder_sidebar_track_arm_chip_emits_arm_intent() {
    let region = BuilderSidebarRegion;
    let track = id::<Track>(2);
    let doc = doc_with_clip();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.state.selection.select_track(track, false);
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 500.0));
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, UiBuilder::new(rect, UiInput::default()))).unwrap();
    let scene = ui.scene(egui::vec2(400.0, 500.0));
    let arm = find_placed_label(&scene.root, "R").expect("arm chip");
    let ui = UiBuilder::new(
        rect,
        UiInput {
            pointer_pos: Some(arm.center()),
            pointer_pressed: true,
            ..Default::default()
        },
    );
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let _ = block_on(region.draw(&mut state, ui)).unwrap();
    assert!(ui_state.intents.iter().any(|intent| matches!(
        intent,
        notwig_ext_core::UiIntent::SetTrackRecordArm { armed: true, .. }
    )));
}

#[test]
fn builder_sidebar_mixer_scale_and_peak_reset() {
    let region = BuilderSidebarRegion;
    let track = id::<Track>(2);
    let doc = doc_with_clip();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.state.selection.select_track(track, false);
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 620.0));
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, UiBuilder::new(rect, UiInput::default()))).unwrap();
    let scene = ui.scene(egui::vec2(400.0, 620.0));
    for label in ["0", "6", "12", "18", "24", "30", "36", "48", "∞"] {
        assert!(
            find_placed_label(&scene.root, label).is_some(),
            "scale {label}"
        );
    }
    let peak = find_placed_label(&scene.root, "Peak -∞ dB").expect("peak readout");
    let ui = UiBuilder::new(
        rect,
        UiInput {
            pointer_pos: Some(peak.center()),
            pointer_pressed: true,
            ..Default::default()
        },
    );
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let _ = block_on(region.draw(&mut state, ui)).unwrap();
    assert!(ui_state.intents.iter().any(|intent| matches!(
        intent,
        notwig_ext_core::UiIntent::ResetTrackMeters { track_id: id } if *id == track
    )));
}

#[test]
fn builder_arranger_add_track_menu_creates_group_tracks() {
    let region = BuilderArrangerRegion::default();
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, UiBuilder::new(rect, UiInput::default()))).unwrap();
    let scene = ui.scene(egui::vec2(800.0, 600.0));
    let add = find_placed_button(&scene.root, "+ Add track").expect("add track button");
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let _ = block_on(region.draw(
        &mut state,
        UiBuilder::new(
            rect,
            UiInput {
                pointer_pos: Some(add.center()),
                pointer_pressed: true,
                ..Default::default()
            },
        ),
    ))
    .unwrap();

    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, UiBuilder::new(rect, UiInput::default()))).unwrap();
    let scene = ui.scene(egui::vec2(800.0, 600.0));
    assert!(find_placed_button(&scene.root, "Audio track").is_some());
    assert!(find_placed_button(&scene.root, "Instrument track").is_some());
    let group = find_placed_button(&scene.root, "Group track").expect("group menu item");
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let _ = block_on(region.draw(
        &mut state,
        UiBuilder::new(
            rect,
            UiInput {
                pointer_pos: Some(group.center()),
                pointer_pressed: true,
                ..Default::default()
            },
        ),
    ))
    .unwrap();
    assert!(ui_state.intents.iter().any(|intent| matches!(
        intent,
        notwig_ext_core::UiIntent::CreateTrack(notwig_core::TrackKind::Group)
    )));
}

#[test]
fn builder_arranger_draws_the_play_start_marker() {
    let region = BuilderArrangerRegion::default();
    let mut ui_state = AppUiState::default();
    let doc = doc();
    let runtime = RuntimeView {
        play_start: notwig_core::TimeMus::new(2, 1),
        ..RuntimeView::default()
    };
    let context = ctx();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(
        &mut state,
        UiBuilder::new(
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0)),
            UiInput::default(),
        ),
    ))
    .unwrap();
    let scene = ui.scene(egui::vec2(800.0, 600.0));
    let marker = find_placed_label(&scene.root, "▶").expect("play start marker");
    eprintln!("MARKER {marker:?}");
}

#[test]
fn builder_arranger_track_toggles_emit_mixer_and_arm_intents() {
    let region = BuilderArrangerRegion::default();
    let doc = doc_with_clip();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, UiBuilder::new(rect, UiInput::default()))).unwrap();
    let scene = ui.scene(egui::vec2(800.0, 600.0));
    let arm = find_placed_label(&scene.root, "R").expect("arm toggle");
    let mute = find_placed_label(&scene.root, "M").expect("mute toggle");
    let solo = find_placed_label(&scene.root, "S").expect("solo toggle");
    for (pos, expected) in [
        (arm.center(), "arm"),
        (mute.center(), "mute"),
        (solo.center(), "solo"),
    ] {
        ui_state.intents.clear();
        let mut state = CoreUiState {
            ui: &mut ui_state,
            doc: &doc,
            runtime: &runtime,
            ctx: &context,
        };
        let _ = block_on(region.draw(
            &mut state,
            UiBuilder::new(
                rect,
                UiInput {
                    pointer_pos: Some(pos),
                    pointer_pressed: true,
                    ..Default::default()
                },
            ),
        ))
        .unwrap();
        assert!(
            ui_state.intents.iter().any(|intent| match expected {
                "arm" => matches!(
                    intent,
                    notwig_ext_core::UiIntent::SetTrackRecordArm { armed: true, .. }
                ),
                "mute" => matches!(
                    intent,
                    notwig_ext_core::UiIntent::SetTrackMixer {
                        mute: Some(true),
                        ..
                    }
                ),
                _ => matches!(
                    intent,
                    notwig_ext_core::UiIntent::SetTrackMixer {
                        solo: Some(true),
                        ..
                    }
                ),
            }),
            "missing {expected} intent"
        );
    }
}

#[test]
#[allow(clippy::items_after_statements)]
fn builder_arranger_track_header_draws_level_meters() {
    let region = BuilderArrangerRegion::default();
    let doc = doc_with_clip();
    let track = id::<Track>(2);
    let theme = notwig_ui::Theme::default();
    let mut runtime = RuntimeView::default();
    runtime.meters.insert(
        track,
        notwig_ext_core::MeterValues {
            peak_l: 0.5,
            peak_r: 0.8,
            ..Default::default()
        },
    );
    let context = ctx();
    let mut ui_state = AppUiState::default();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(
        &mut state,
        UiBuilder::new(
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0)),
            UiInput::default(),
        ),
    ))
    .unwrap();
    let scene = ui.scene(egui::vec2(800.0, 600.0));
    fn meter_bars(
        node: &notwig_ext_core::ui_layout::PlacedNode,
        accent: notwig_ext_core::ui_layout::UiColor,
    ) -> usize {
        let mut count = 0;
        if let notwig_ext_core::ui_layout::PlacedKind::Shape {
            shape:
                notwig_ext_core::ui_layout::UiShape::Rect {
                    rect,
                    fill: Some(fill),
                    ..
                },
        } = &node.kind
            && (rect.width() - 2.0).abs() < 0.01
            && rect.height() > 0.1
            && *fill == accent
        {
            count += 1;
        }
        count
            + node
                .children
                .iter()
                .map(|child| meter_bars(child, accent))
                .sum::<usize>()
    }
    assert_eq!(meter_bars(&scene.root, theme.accent), 2);
}

#[test]
fn builder_midi_editor_trims_a_note_start() {
    let region = BuilderMidiEditorRegion::default();
    let doc = doc_with_clip();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.midi_editor = Some(MidiEditorState::new(id::<Clip>(60)));
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    for (x, pressed) in [(12.0, true), (90.0, false)] {
        let _ = context.run(
            egui::RawInput {
                screen_rect: Some(screen),
                events: vec![
                    egui::Event::PointerMoved(egui::pos2(x, 140.0)),
                    egui::Event::PointerButton {
                        pos: egui::pos2(x, 140.0),
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::default(),
                    },
                ],
                ..Default::default()
            },
            |ctx| {
                let mut state = CoreUiState {
                    ui: &mut ui_state,
                    doc: &doc,
                    runtime: &runtime,
                    ctx,
                };
                let _ = block_on(region.draw(&mut state, root())).unwrap();
            },
        );
    }
    assert!(
        ui_state
            .intents
            .iter()
            .any(|intent| matches!(intent, notwig_ext_core::UiIntent::EditMidiNotes { .. }))
    );
}

#[test]
#[allow(clippy::items_after_statements)]
fn builder_midi_velocity_lane_draws_note_handles() {
    let region = BuilderMidiEditorRegion::default();
    let doc = doc_with_clip();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.midi_editor = Some(MidiEditorState::new(id::<Clip>(60)));
    let theme = notwig_ui::Theme::default();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, root())).unwrap();
    let scene = ui.scene(vec2(400.0, 300.0));
    fn handles(
        node: &notwig_ext_core::ui_layout::PlacedNode,
        color: notwig_ext_core::ui_layout::UiColor,
    ) -> usize {
        let mut count = 0;
        if let notwig_ext_core::ui_layout::PlacedKind::Shape {
            shape:
                notwig_ext_core::ui_layout::UiShape::Rect {
                    rect,
                    fill: Some(fill),
                    ..
                },
        } = &node.kind
            && (rect.width() - 5.0).abs() < 0.01
            && (rect.height() - 3.0).abs() < 0.01
            && *fill == color
        {
            count += 1;
        }
        count
            + node
                .children
                .iter()
                .map(|child| handles(child, color))
                .sum::<usize>()
    }
    assert!(handles(&scene.root, theme.text) >= 1);
}

#[test]
fn builder_device_browser_supports_keyboard_and_search() {
    let shell = BuilderShellRegion::with_regions(
        Arc::new(BuilderSidebarRegion),
        Arc::new(BuilderArrangerRegion::default()),
        Arc::new(BuilderAudioEditorRegion),
        Arc::new(BuilderMidiEditorRegion::default()),
        Arc::new(BuilderDeviceEditorRegion),
        Arc::new(BuilderAutomationEditorRegion),
    );
    let doc = doc_with_clip();
    let track = id::<Track>(2);
    let chain = id::<DeviceChain>(102);
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.open_device_browser(track, chain, 0);
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0));
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![egui::Event::Key {
                key: egui::Key::ArrowDown,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::default(),
            }],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = block_on(shell.draw(&mut state, root())).unwrap();
        },
    );
    assert_eq!(
        ui_state
            .device_browser
            .as_ref()
            .map(|browser| browser.selected),
        Some(1)
    );
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![egui::Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::default(),
            }],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = block_on(shell.draw(&mut state, root())).unwrap();
        },
    );
    assert!(ui_state.device_browser.is_none());
    assert!(ui_state.intents.iter().any(|intent| matches!(
        intent,
        notwig_ext_core::UiIntent::InsertStockDevice { type_id, .. }
            if type_id == notwig_core::dsp::stock::EQ_TYPE_ID
    )));

    ui_state.open_device_browser(track, chain, 0);
    if let Some(browser) = ui_state.device_browser.as_mut() {
        browser.search = "nothing".into();
    }
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(shell.draw(&mut state, root())).unwrap();
    let scene = ui.scene(vec2(1280.0, 800.0));
    assert!(find_placed_label(&scene.root, "No devices match the search.").is_some());
}

#[test]
fn builder_shell_persists_extension_panel_height_within_bounds() {
    let shell = BuilderShellRegion::with_regions(
        Arc::new(BuilderSidebarRegion),
        Arc::new(BuilderArrangerRegion::default()),
        Arc::new(BuilderAudioEditorRegion),
        Arc::new(BuilderMidiEditorRegion::default()),
        Arc::new(BuilderDeviceEditorRegion),
        Arc::new(BuilderAutomationEditorRegion),
    );
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.open_extension_bottom_panel("test.panel");
    ui_state.extension_panel_height = 5000.0;
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(shell.draw(&mut state, root())).unwrap();
    let scene = ui.scene(vec2(1280.0, 800.0));
    assert!(find_placed_label(&scene.root, "Extension Panel").is_some());
    assert!(ui_state.extension_panel_height <= 560.0);
    assert!(ui_state.extension_panel_height >= 100.0);
}

#[test]
#[allow(clippy::items_after_statements)]
fn builder_device_editor_renders_bool_enum_and_formatted_params() {
    let region = BuilderDeviceEditorRegion;
    let track = id::<Track>(2);
    let chain = id::<DeviceChain>(102);
    let eq = id::<notwig_core::ids::Device>(302);
    let doc = apply(
        &doc_with_clip(),
        &Command::new(CommandPayload::InsertDevice {
            id: eq,
            type_id: notwig_core::dsp::stock::EQ_TYPE_ID.to_owned(),
            version: None,
            kind: notwig_core::DeviceKind::AudioFx,
            target_chain: chain,
            index: None,
            child_chain_ids: Vec::new(),
            name: Some("EQ".into()),
        }),
    )
    .unwrap()
    .doc;
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.currently_opened = Some(notwig_ext_core::OpenedEditor::DeviceEditor);
    ui_state.state.selection.select_device(eq, track, false);
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(700.0, 300.0));
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, UiBuilder::new(rect, UiInput::default()))).unwrap();
    let scene = ui.scene(egui::vec2(700.0, 300.0));
    let enabled = find_placed_label(&scene.root, "Band 1 Enabled").expect("bool param");
    assert!(find_placed_label(&scene.root, "Band 1 Type · 0").is_none());
    assert!(find_placed_button(&scene.root, "Band 1 Type · 0").is_some());
    fn has_prefix(node: &notwig_ext_core::ui_layout::PlacedNode, prefix: &str) -> bool {
        if let notwig_ext_core::ui_layout::PlacedKind::Label { text, .. } = &node.kind
            && text.starts_with(prefix)
        {
            return true;
        }
        node.children.iter().any(|child| has_prefix(child, prefix))
    }
    assert!(has_prefix(&scene.root, "Band 1 Frequency · "));
    assert!(find_placed_label(&scene.root, "EQ response").is_some());
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let _ = block_on(region.draw(
        &mut state,
        UiBuilder::new(
            rect,
            UiInput {
                pointer_pos: Some(enabled.center()),
                pointer_pressed: true,
                ..Default::default()
            },
        ),
    ))
    .unwrap();
    assert!(ui_state.intents.iter().any(|intent| matches!(
        intent,
        notwig_ext_core::UiIntent::SetParam {
            value: notwig_core::ParamValue::Bool(_),
            ..
        }
    )));
}

#[test]
fn builder_settings_nav_switches_categories() {
    let shell = BuilderShellRegion::with_regions(
        Arc::new(BuilderSidebarRegion),
        Arc::new(BuilderArrangerRegion::default()),
        Arc::new(BuilderAudioEditorRegion),
        Arc::new(BuilderMidiEditorRegion::default()),
        Arc::new(BuilderDeviceEditorRegion),
        Arc::new(BuilderAutomationEditorRegion),
    );
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.settings_open = true;
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0));
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(shell.draw(&mut state, root())).unwrap();
    let _ = ui;
    ui_state.window_rects.insert(
        "settings".into(),
        egui::Rect::from_min_size(egui::pos2(190.0, 40.0), egui::vec2(900.0, 620.0)),
    );
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(shell.draw(&mut state, UiBuilder::new(rect, UiInput::default()))).unwrap();
    let scene = ui.scene(egui::vec2(1280.0, 800.0));
    let audio = find_placed_label(&scene.root, "Audio").expect("Audio nav");
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let _ = block_on(shell.draw(
        &mut state,
        UiBuilder::new(
            rect,
            UiInput {
                pointer_pos: Some(audio.center()),
                pointer_pressed: true,
                ..Default::default()
            },
        ),
    ))
    .unwrap();
    assert_eq!(
        ui_state.settings_category,
        notwig_ext_core::SettingsCategory::Audio
    );
}

#[test]
fn builder_device_browser_row_click_inserts_a_device() {
    let shell = BuilderShellRegion::with_regions(
        Arc::new(BuilderSidebarRegion),
        Arc::new(BuilderArrangerRegion::default()),
        Arc::new(BuilderAudioEditorRegion),
        Arc::new(BuilderMidiEditorRegion::default()),
        Arc::new(BuilderDeviceEditorRegion),
        Arc::new(BuilderAutomationEditorRegion),
    );
    let doc = doc_with_clip();
    let track = id::<Track>(2);
    let chain = id::<DeviceChain>(102);
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.open_device_browser(track, chain, 0);
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0));
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(shell.draw(&mut state, UiBuilder::new(rect, UiInput::default()))).unwrap();
    let scene = ui.scene(egui::vec2(1280.0, 800.0));
    let tool = find_placed_label(&scene.root, "> Tool").expect("selected Tool row");
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let _ = block_on(shell.draw(
        &mut state,
        UiBuilder::new(
            rect,
            UiInput {
                pointer_pos: Some(tool.center()),
                pointer_pressed: true,
                ..Default::default()
            },
        ),
    ))
    .unwrap();
    assert!(ui_state.intents.iter().any(|intent| matches!(
        intent,
        notwig_ext_core::UiIntent::InsertStockDevice { type_id, .. }
            if type_id == notwig_core::dsp::stock::TOOL_TYPE_ID
    )));
}

#[test]
fn builder_editor_regions_fill_the_available_height() {
    let context = ctx();
    let runtime = RuntimeView::default();
    let audio_doc = doc_with_audio_clip();
    let mut ui_state = AppUiState::default();
    ui_state.clip_editor = Some(ClipEditorState::new(id::<Clip>(60)));
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &audio_doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(BuilderAudioEditorRegion.draw(
        &mut state,
        UiBuilder::new(
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 420.0)),
            UiInput::default(),
        ),
    ))
    .unwrap();
    assert!(ui.size().y >= 420.0);

    let midi_doc = doc_with_clip();
    let mut ui_state = AppUiState::default();
    ui_state.midi_editor = Some(MidiEditorState::new(id::<Clip>(60)));
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &midi_doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(BuilderMidiEditorRegion::default().draw(
        &mut state,
        UiBuilder::new(
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 440.0)),
            UiInput::default(),
        ),
    ))
    .unwrap();
    assert!(ui.size().y >= 440.0);
}

#[test]
fn builder_midi_editor_centres_initial_pitch_scroll() {
    let region = BuilderMidiEditorRegion::default();
    let mut doc = doc_with_clip();
    if let Some(clip) = doc.arranger.clips.get_mut(&id::<Clip>(60))
        && let notwig_core::ClipPayload::Midi(midi) = &mut clip.payload
    {
        midi.notes[0].pitch = 20;
    }
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.midi_editor = Some(MidiEditorState::new(id::<Clip>(60)));
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let _ = block_on(region.draw(
        &mut state,
        UiBuilder::new(
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 440.0)),
            UiInput::default(),
        ),
    ))
    .unwrap();
    let pitch_scroll = ui_state
        .midi_editor
        .as_ref()
        .map_or(36.0, |editor| editor.pitch_scroll);
    assert!((pitch_scroll - 36.0).abs() > f32::EPSILON);
}

#[test]
fn builder_device_editor_opens_plugin_windows() {
    let region = BuilderDeviceEditorRegion;
    let track = id::<Track>(2);
    let chain = id::<DeviceChain>(102);
    let plugin_id = id::<notwig_core::ids::Device>(401);
    let type_id = "example.plugin";
    let doc = apply(
        &doc_with_clip(),
        &Command::new(CommandPayload::InsertDevice {
            id: plugin_id,
            type_id: type_id.to_owned(),
            version: None,
            kind: notwig_core::DeviceKind::AudioFx,
            target_chain: chain,
            index: None,
            child_chain_ids: Vec::new(),
            name: Some("Example".into()),
        }),
    )
    .unwrap()
    .doc;
    let runtime = RuntimeView {
        plugins: vec![notwig_ext_core::PluginEntry {
            type_id: type_id.to_owned(),
            name: "Example".into(),
            vendor: "Vendor".into(),
            is_instrument: false,
            kind: notwig_core::DeviceKind::AudioFx,
        }],
        ..RuntimeView::default()
    };
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.currently_opened = Some(notwig_ext_core::OpenedEditor::DeviceEditor);
    ui_state
        .state
        .selection
        .select_device(plugin_id, track, false);
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(700.0, 300.0));
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, UiBuilder::new(rect, UiInput::default()))).unwrap();
    let scene = ui.scene(egui::vec2(700.0, 300.0));
    let open = find_placed_button(&scene.root, "Open plugin window").expect("plugin button");
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let _ = block_on(region.draw(
        &mut state,
        UiBuilder::new(
            rect,
            UiInput {
                pointer_pos: Some(open.center()),
                pointer_pressed: true,
                ..Default::default()
            },
        ),
    ))
    .unwrap();
    assert!(ui_state.intents.iter().any(|intent| matches!(
        intent,
        notwig_ext_core::UiIntent::OpenPluginWindow { device_id } if *device_id == plugin_id
    )));
}

#[test]
fn builder_device_editor_has_the_legacy_empty_state() {
    let region = BuilderDeviceEditorRegion;
    let doc = doc();
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.currently_opened = Some(notwig_ext_core::OpenedEditor::DeviceEditor);
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, root())).unwrap();
    let scene = ui.scene(vec2(400.0, 300.0));
    assert!(find_placed_label(&scene.root, "Select an Arrangement Lane to edit.").is_some());
}

#[test]
#[allow(clippy::items_after_statements)]
fn builder_device_editor_drags_eq_band_handles() {
    let region = BuilderDeviceEditorRegion;
    let track = id::<Track>(2);
    let chain = id::<DeviceChain>(102);
    let eq = id::<notwig_core::ids::Device>(302);
    let mut doc = apply(
        &doc_with_clip(),
        &Command::new(CommandPayload::InsertDevice {
            id: eq,
            type_id: notwig_core::dsp::stock::EQ_TYPE_ID.to_owned(),
            version: None,
            kind: notwig_core::DeviceKind::AudioFx,
            target_chain: chain,
            index: None,
            child_chain_ids: Vec::new(),
            name: Some("EQ".into()),
        }),
    )
    .unwrap()
    .doc;
    if let Some(device) = doc.devices.get_mut(&eq) {
        device.param_values.insert(
            notwig_core::dsp::stock::band_param(0, 0),
            notwig_core::ParamValue::Bool(true),
        );
        device.param_values.insert(
            notwig_core::dsp::stock::band_param(0, 2),
            notwig_core::ParamValue::F64(1000.0),
        );
        device.param_values.insert(
            notwig_core::dsp::stock::band_param(0, 3),
            notwig_core::ParamValue::F64(6.0),
        );
    }
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.currently_opened = Some(notwig_ext_core::OpenedEditor::DeviceEditor);
    ui_state.state.selection.select_device(eq, track, false);
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(700.0, 300.0));
    let theme = notwig_ui::Theme::default();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, UiBuilder::new(rect, UiInput::default()))).unwrap();
    let scene = ui.scene(egui::vec2(700.0, 300.0));
    fn handle_center(
        node: &notwig_ext_core::ui_layout::PlacedNode,
        accent: notwig_ext_core::ui_layout::UiColor,
    ) -> Option<egui::Pos2> {
        if let notwig_ext_core::ui_layout::PlacedKind::Shape {
            shape:
                notwig_ext_core::ui_layout::UiShape::Circle {
                    center,
                    radius,
                    fill: Some(fill),
                    ..
                },
        } = &node.kind
            && (*radius - 4.5).abs() < 0.01
            && *fill == accent
        {
            return Some(node.rect.min + center.to_vec2());
        }
        node.children
            .iter()
            .find_map(|child| handle_center(child, accent))
    }
    let center = handle_center(&scene.root, theme.accent).expect("EQ band handle");
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let _ = block_on(region.draw(
        &mut state,
        UiBuilder::new(
            rect,
            UiInput {
                pointer_pos: Some(center),
                pointer_down: true,
                pointer_delta: vec2(24.0, -6.0),
                active_id: Some("device.eq.band.0".into()),
                ..Default::default()
            },
        ),
    ))
    .unwrap();
    assert!(ui_state.intents.iter().any(|intent| matches!(
        intent,
        notwig_ext_core::UiIntent::SetParam { param_id, value, .. }
            if *param_id == notwig_core::dsp::stock::band_param(0, 2)
                && value.as_f64().is_some_and(|value| value > 1000.0)
    )));
}

#[test]
#[allow(clippy::items_after_statements)]
fn builder_device_editor_filters_plugin_parameters() {
    let region = BuilderDeviceEditorRegion;
    let track = id::<Track>(2);
    let chain = id::<DeviceChain>(102);
    let tool = id::<notwig_core::ids::Device>(301);
    let doc = apply(
        &doc_with_clip(),
        &Command::new(CommandPayload::InsertDevice {
            id: tool,
            type_id: notwig_core::dsp::stock::TOOL_TYPE_ID.to_owned(),
            version: None,
            kind: notwig_core::DeviceKind::AudioFx,
            target_chain: chain,
            index: None,
            child_chain_ids: Vec::new(),
            name: Some("Tool".into()),
        }),
    )
    .unwrap()
    .doc;
    let runtime = RuntimeView {
        plugins: vec![notwig_ext_core::PluginEntry {
            type_id: notwig_core::dsp::stock::TOOL_TYPE_ID.to_owned(),
            name: "Tool".into(),
            vendor: "Notwig".into(),
            is_instrument: false,
            kind: notwig_core::DeviceKind::AudioFx,
        }],
        ..RuntimeView::default()
    };
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.currently_opened = Some(notwig_ext_core::OpenedEditor::DeviceEditor);
    ui_state.state.selection.select_device(tool, track, false);
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(700.0, 400.0));
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, UiBuilder::new(rect, UiInput::default()))).unwrap();
    let scene = ui.scene(egui::vec2(700.0, 400.0));
    assert!(find_placed_label(&scene.root, "Pan · 0.00").is_some());

    ui_state.device_param_search = "Pan".into();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, UiBuilder::new(rect, UiInput::default()))).unwrap();
    let scene = ui.scene(egui::vec2(700.0, 400.0));
    assert!(find_placed_label(&scene.root, "Pan · 0.00").is_some());
    fn has_prefix(node: &notwig_ext_core::ui_layout::PlacedNode, prefix: &str) -> bool {
        if let notwig_ext_core::ui_layout::PlacedKind::Label { text, .. } = &node.kind
            && text.starts_with(prefix)
        {
            return true;
        }
        node.children.iter().any(|child| has_prefix(child, prefix))
    }
    assert!(!has_prefix(&scene.root, "Input Gain ·"));
}

#[test]
fn builder_device_editor_opens_insertion_browser() {
    let region = BuilderDeviceEditorRegion;
    let track = id::<Track>(2);
    let chain = id::<DeviceChain>(102);
    let tool = id::<notwig_core::ids::Device>(301);
    let doc = apply(
        &doc_with_clip(),
        &Command::new(CommandPayload::InsertDevice {
            id: tool,
            type_id: notwig_core::dsp::stock::TOOL_TYPE_ID.to_owned(),
            version: None,
            kind: notwig_core::DeviceKind::AudioFx,
            target_chain: chain,
            index: None,
            child_chain_ids: Vec::new(),
            name: Some("Tool".into()),
        }),
    )
    .unwrap()
    .doc;
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.currently_opened = Some(notwig_ext_core::OpenedEditor::DeviceEditor);
    ui_state.state.selection.select_device(tool, track, false);
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(700.0, 400.0));
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, UiBuilder::new(rect, UiInput::default()))).unwrap();
    let scene = ui.scene(egui::vec2(700.0, 400.0));
    let add = find_placed_button(&scene.root, "+").expect("insertion point");
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let _ = block_on(region.draw(
        &mut state,
        UiBuilder::new(
            rect,
            UiInput {
                pointer_pos: Some(add.center()),
                pointer_pressed: true,
                ..Default::default()
            },
        ),
    ))
    .unwrap();
    assert_eq!(
        ui_state
            .device_browser
            .as_ref()
            .map(|browser| browser.index),
        Some(1)
    );
}

#[test]
fn builder_arranger_draws_audio_drop_preview() {
    let region = BuilderArrangerRegion::default();
    let doc = doc_with_clip();
    let track = id::<Track>(2);
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.drag_preview = Some(notwig_ext_core::DragPreview {
        path: "loop.wav".into(),
        target: notwig_ext_core::DropAudioTarget::Track(track),
        at: notwig_core::TimeMus::new(1, 1),
        duration: notwig_core::TimeMus::new(2, 1),
        analyzing: false,
    });
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(
        &mut state,
        UiBuilder::new(
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0)),
            UiInput::default(),
        ),
    ))
    .unwrap();
    let scene = ui.scene(egui::vec2(800.0, 600.0));
    assert!(find_placed_label(&scene.root, "loop.wav").is_some());
}

#[test]
fn builder_arranger_groups_selected_tracks_from_the_menu() {
    let region = BuilderArrangerRegion::default();
    let first = id::<Track>(2);
    let second = id::<Track>(3);
    let doc = apply(
        &doc_with_clip(),
        &Command::new(CommandPayload::CreateTrack {
            id: second,
            chain_id: id::<DeviceChain>(103),
            kind: TrackKind::Audio,
            name: "Second".into(),
            parent: None,
            index: None,
            color: None,
        }),
    )
    .unwrap()
    .doc;
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.state.selection.select_track(first, false);
    ui_state.state.selection.select_track(second, true);
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 600.0));
    let header = egui::pos2(50.0, 48.0);
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![
                egui::Event::PointerMoved(header),
                egui::Event::PointerButton {
                    pos: header,
                    button: egui::PointerButton::Secondary,
                    pressed: true,
                    modifiers: egui::Modifiers::default(),
                },
            ],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = block_on(region.draw(
                &mut state,
                UiBuilder::new(
                    egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 600.0)),
                    UiInput::default(),
                ),
            ))
            .unwrap();
        },
    );
    let mut group = None;
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let ui = block_on(region.draw(&mut state, root())).unwrap();
            let scene = ui.scene(vec2(400.0, 600.0));
            group = find_placed_button(&scene.root, "Group selected tracks");
        },
    );
    let group = group.expect("group selected tracks menu item");
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![
                egui::Event::PointerMoved(group.center()),
                egui::Event::PointerButton {
                    pos: group.center(),
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::default(),
                },
            ],
            ..Default::default()
        },
        |ctx| {
            let ui = UiBuilder::new(
                egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 600.0)),
                UiInput {
                    pointer_pos: Some(group.center()),
                    pointer_pressed: true,
                    ..Default::default()
                },
            );
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = block_on(region.draw(&mut state, ui)).unwrap();
        },
    );
    assert!(ui_state.intents.iter().any(|intent| matches!(
        intent,
        notwig_ext_core::UiIntent::GroupTracks { tracks }
            if tracks.contains(&first) && tracks.contains(&second)
    )));
}

#[test]
fn builder_arranger_opens_device_editor_on_track_double_click() {
    let region = BuilderArrangerRegion::default();
    let doc = doc_with_clip();
    let runtime = RuntimeView::default();
    let context = egui::Context::default();
    let mut ui_state = AppUiState::default();
    ui_state.currently_opened = None;
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 300.0));
    let pos = egui::pos2(50.0, 60.0);
    let frames = [
        (0.0, vec![egui::Event::PointerMoved(pos)]),
        (0.1, vec![pointer_event(pos, true)]),
        (0.11, vec![pointer_event(pos, false)]),
        (0.2, vec![pointer_event(pos, true)]),
        (0.21, vec![pointer_event(pos, false)]),
    ];
    for (time, events) in frames {
        let _ = context.run(
            egui::RawInput {
                screen_rect: Some(screen),
                time: Some(time),
                events,
                ..Default::default()
            },
            |ctx| {
                let mut state = CoreUiState {
                    ui: &mut ui_state,
                    doc: &doc,
                    runtime: &runtime,
                    ctx,
                };
                let _ = block_on(region.draw(&mut state, root())).unwrap();
            },
        );
    }
    assert_eq!(
        ui_state.currently_opened,
        Some(notwig_ext_core::OpenedEditor::DeviceEditor)
    );
}

#[test]
fn builder_arranger_opens_clip_editors_on_double_click() {
    let region = BuilderArrangerRegion::default();
    let doc = doc_with_clip();
    let runtime = RuntimeView::default();
    let context = egui::Context::default();
    let mut ui_state = AppUiState::default();
    ui_state.currently_opened = None;
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 300.0));
    let pos = egui::pos2(350.0, 70.0);
    let frames = [
        (0.0, vec![egui::Event::PointerMoved(pos)]),
        (0.1, vec![pointer_event(pos, true)]),
        (0.11, vec![pointer_event(pos, false)]),
        (0.2, vec![pointer_event(pos, true)]),
        (0.21, vec![pointer_event(pos, false)]),
    ];
    for (time, events) in frames {
        let _ = context.run(
            egui::RawInput {
                screen_rect: Some(screen),
                time: Some(time),
                events,
                ..Default::default()
            },
            |ctx| {
                let mut state = CoreUiState {
                    ui: &mut ui_state,
                    doc: &doc,
                    runtime: &runtime,
                    ctx,
                };
                let _ = block_on(region.draw(&mut state, root())).unwrap();
            },
        );
    }
    assert_eq!(
        ui_state.currently_opened,
        Some(notwig_ext_core::OpenedEditor::MidiEditor)
    );
    assert!(ui_state.midi_editor.is_some());
}

#[test]
fn builder_arranger_clicks_select_clips_additively() {
    let region = BuilderArrangerRegion::default();
    let doc = doc_with_clip();
    let clip = id::<Clip>(60);
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 300.0));
    let pos = egui::pos2(350.0, 70.0);
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let _ = block_on(region.draw(
        &mut state,
        UiBuilder::new(
            rect,
            UiInput {
                pointer_pos: Some(pos),
                pointer_pressed: true,
                ..Default::default()
            },
        ),
    ))
    .unwrap();
    assert!(ui_state.state.selection.clips.contains(&clip));

    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(rect),
            events: vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers {
                        shift: true,
                        ..Default::default()
                    },
                },
            ],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = block_on(region.draw(
                &mut state,
                UiBuilder::new(
                    rect,
                    UiInput {
                        pointer_pos: Some(pos),
                        pointer_pressed: true,
                        shift: true,
                        ..Default::default()
                    },
                ),
            ))
            .unwrap();
        },
    );
    assert!(!ui_state.state.selection.clips.contains(&clip));
}

#[test]
fn builder_arranger_shift_click_selects_a_track_range() {
    let region = BuilderArrangerRegion::default();
    let first = id::<Track>(2);
    let second = id::<Track>(3);
    let doc = apply(
        &doc_with_clip(),
        &Command::new(CommandPayload::CreateTrack {
            id: second,
            chain_id: id::<DeviceChain>(103),
            kind: TrackKind::Audio,
            name: "Track 3".into(),
            parent: None,
            index: None,
            color: None,
        }),
    )
    .unwrap()
    .doc;
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.state.selection.select_track(first, false);
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 300.0));
    let pos = egui::pos2(50.0, 38.0 + 64.0 + 10.0);
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(rect),
            events: vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers {
                        shift: true,
                        ..Default::default()
                    },
                },
            ],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = block_on(region.draw(
                &mut state,
                UiBuilder::new(
                    rect,
                    UiInput {
                        pointer_pos: Some(pos),
                        pointer_pressed: true,
                        shift: true,
                        ..Default::default()
                    },
                ),
            ))
            .unwrap();
        },
    );
    assert!(ui_state.state.selection.tracks.contains(&first));
    assert!(ui_state.state.selection.tracks.contains(&second));
}

#[test]
#[allow(clippy::items_after_statements)]
fn builder_arranger_track_header_toggles_automation_lanes() {
    let region = BuilderArrangerRegion::default();
    let doc = doc_with_clip();
    let track = id::<Track>(2);
    let runtime = RuntimeView::default();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, UiBuilder::new(rect, UiInput::default()))).unwrap();
    let scene = ui.scene(egui::vec2(800.0, 600.0));
    let row = *ui_state.track_rows.get(&track).expect("track row");
    fn find_a(
        node: &notwig_ext_core::ui_layout::PlacedNode,
        row: egui::Rect,
    ) -> Option<egui::Rect> {
        if let notwig_ext_core::ui_layout::PlacedKind::Label { text, .. } = &node.kind
            && text == "A"
            && row.contains(node.rect.center())
        {
            return Some(node.rect);
        }
        node.children.iter().find_map(|child| find_a(child, row))
    }
    let automation = find_a(&scene.root, row).expect("automation toggle");
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let _ = block_on(region.draw(
        &mut state,
        UiBuilder::new(
            rect,
            UiInput {
                pointer_pos: Some(automation.center()),
                pointer_pressed: true,
                ..Default::default()
            },
        ),
    ))
    .unwrap();
    assert!(ui_state.automation_visible_tracks.contains(&track));
}

#[test]
fn builder_settings_extension_cards_show_vendor_and_targets() {
    let shell = BuilderShellRegion::with_regions(
        Arc::new(BuilderSidebarRegion),
        Arc::new(BuilderArrangerRegion::default()),
        Arc::new(BuilderAudioEditorRegion),
        Arc::new(BuilderMidiEditorRegion::default()),
        Arc::new(BuilderDeviceEditorRegion),
        Arc::new(BuilderAutomationEditorRegion),
    );
    let mut ui_state = AppUiState::default();
    ui_state.settings_open = true;
    ui_state.settings_category = notwig_ext_core::SettingsCategory::Extensions;
    let runtime = RuntimeView {
        extensions: vec![notwig_ext_core::ExtensionInfoView {
            id: "example.ext".into(),
            name: "Example".into(),
            vendor: "Vendor".into(),
            version: "1.2.3".into(),
            description: Some("Example extension".into()),
            image_path: None,
            status: notwig_ext_core::ExtensionStatusView::Loaded,
            enabled: true,
            device_count: 2,
            targets: vec!["linux".into(), "windows".into()],
            installed_hash: Some("abc".into()),
            error: None,
        }],
        ..RuntimeView::default()
    };
    let doc = doc();
    let context = ctx();
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(shell.draw(&mut state, root())).unwrap();
    let scene = ui.scene(vec2(400.0, 300.0));
    assert!(
        find_placed_label(
            &scene.root,
            "Example · Vendor · v1.2.3 · 2 device(s) · Loaded"
        )
        .is_some()
    );
    assert!(find_placed_label(&scene.root, "Targets: linux, windows").is_some());
}

#[test]
fn builder_settings_extension_filters_cards() {
    let shell = BuilderShellRegion::with_regions(
        Arc::new(BuilderSidebarRegion),
        Arc::new(BuilderArrangerRegion::default()),
        Arc::new(BuilderAudioEditorRegion),
        Arc::new(BuilderMidiEditorRegion::default()),
        Arc::new(BuilderDeviceEditorRegion),
        Arc::new(BuilderAutomationEditorRegion),
    );
    let installed = notwig_ext_core::ExtensionInfoView {
        id: "installed.ext".into(),
        name: "Installed".into(),
        vendor: "Vendor".into(),
        version: "1.0.0".into(),
        description: None,
        image_path: None,
        status: notwig_ext_core::ExtensionStatusView::Loaded,
        enabled: true,
        device_count: 1,
        targets: Vec::new(),
        installed_hash: Some("hash".into()),
        error: None,
    };
    let available = notwig_ext_core::ExtensionInfoView {
        id: "available.ext".into(),
        name: "Available".into(),
        vendor: "Vendor".into(),
        version: "1.0.0".into(),
        description: None,
        image_path: None,
        status: notwig_ext_core::ExtensionStatusView::Discovered,
        enabled: false,
        device_count: 1,
        targets: Vec::new(),
        installed_hash: None,
        error: None,
    };
    let runtime = RuntimeView {
        extensions: vec![installed, available],
        ..RuntimeView::default()
    };
    let doc = doc();
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.settings_open = true;
    ui_state.settings_category = notwig_ext_core::SettingsCategory::Extensions;
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0));
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(shell.draw(&mut state, UiBuilder::new(rect, UiInput::default()))).unwrap();
    let scene = ui.scene(egui::vec2(1280.0, 800.0));
    let available_button =
        find_placed_button(&scene.root, "Available (1)").expect("available filter");
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let _ = block_on(shell.draw(
        &mut state,
        UiBuilder::new(
            rect,
            UiInput {
                pointer_pos: Some(available_button.center()),
                pointer_pressed: true,
                ..Default::default()
            },
        ),
    ))
    .unwrap();
    assert_eq!(ui_state.extension_filter, 1);
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(shell.draw(&mut state, UiBuilder::new(rect, UiInput::default()))).unwrap();
    let scene = ui.scene(egui::vec2(1280.0, 800.0));
    assert!(
        find_placed_label(
            &scene.root,
            "Available · Vendor · v1.0.0 · 1 device(s) · Discovered"
        )
        .is_some()
    );
    assert!(
        find_placed_label(
            &scene.root,
            "Installed · Vendor · v1.0.0 · 1 device(s) · Loaded"
        )
        .is_none()
    );
}

#[test]
fn builder_settings_extensions_show_empty_state() {
    let shell = BuilderShellRegion::with_regions(
        Arc::new(BuilderSidebarRegion),
        Arc::new(BuilderArrangerRegion::default()),
        Arc::new(BuilderAudioEditorRegion),
        Arc::new(BuilderMidiEditorRegion::default()),
        Arc::new(BuilderDeviceEditorRegion),
        Arc::new(BuilderAutomationEditorRegion),
    );
    let doc = doc();
    let runtime = RuntimeView {
        extension_index_loading: true,
        ..RuntimeView::default()
    };
    let context = ctx();
    let mut ui_state = AppUiState::default();
    ui_state.settings_open = true;
    ui_state.settings_category = notwig_ext_core::SettingsCategory::Extensions;
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(shell.draw(&mut state, root())).unwrap();
    let scene = ui.scene(vec2(400.0, 300.0));
    assert!(find_placed_label(&scene.root, "No extensions installed.").is_some());
    assert!(find_placed_label(&scene.root, "Loading extension index…").is_some());
}

#[test]
fn builder_arranger_scrolls_tracks_vertically() {
    let region = BuilderArrangerRegion::default();
    let mut doc = doc();
    for offset in 0..12u128 {
        doc = apply(
            &doc,
            &Command::new(CommandPayload::CreateTrack {
                id: id::<Track>(2 + offset),
                chain_id: id::<DeviceChain>(102 + offset),
                kind: TrackKind::Audio,
                name: format!("Track {}", offset + 1),
                parent: None,
                index: None,
                color: None,
            }),
        )
        .unwrap()
        .doc;
    }
    let runtime = RuntimeView::default();
    let context = egui::Context::default();
    let mut ui_state = AppUiState::default();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    let pos = egui::pos2(300.0, 200.0);
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![
                egui::Event::PointerMoved(pos),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, -120.0),
                    modifiers: egui::Modifiers::default(),
                },
            ],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = block_on(region.draw(&mut state, root())).unwrap();
        },
    );
    assert!(ui_state.arranger_scroll_y > 0.0);
}

#[test]
fn builder_arranger_wheel_zooms_and_pans() {
    let region = BuilderArrangerRegion::default();
    let doc = doc_with_clip();
    let runtime = RuntimeView::default();
    let context = egui::Context::default();
    let mut ui_state = AppUiState::default();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    let pos = egui::pos2(300.0, 200.0);
    let old_ppb = ui_state.state.viewport.pixels_per_beat;
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            modifiers: egui::Modifiers {
                command: true,
                ..Default::default()
            },
            events: vec![
                egui::Event::PointerMoved(pos),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, 120.0),
                    modifiers: egui::Modifiers {
                        command: true,
                        ..Default::default()
                    },
                },
            ],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = block_on(region.draw(&mut state, root())).unwrap();
        },
    );
    assert!(ui_state.state.viewport.pixels_per_beat > old_ppb);

    ui_state.state.viewport.start = notwig_core::TimeMus::zero();
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            modifiers: egui::Modifiers {
                shift: true,
                ..Default::default()
            },
            events: vec![
                egui::Event::PointerMoved(pos),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, -120.0),
                    modifiers: egui::Modifiers {
                        shift: true,
                        ..Default::default()
                    },
                },
            ],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = block_on(region.draw(&mut state, root())).unwrap();
        },
    );
    assert!(ui_state.state.viewport.start > notwig_core::TimeMus::zero());
}

#[test]
fn builder_arranger_middle_drag_pans() {
    let region = BuilderArrangerRegion::default();
    let doc = doc_with_clip();
    let runtime = RuntimeView::default();
    let context = egui::Context::default();
    let mut ui_state = AppUiState::default();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    let start = egui::pos2(300.0, 200.0);
    let end = egui::pos2(250.0, 200.0);
    for (events, time) in [
        (
            vec![
                egui::Event::PointerMoved(start),
                egui::Event::PointerButton {
                    pos: start,
                    button: egui::PointerButton::Middle,
                    pressed: true,
                    modifiers: egui::Modifiers::default(),
                },
            ],
            0.0,
        ),
        (vec![egui::Event::PointerMoved(end)], 0.1),
    ] {
        let _ = context.run(
            egui::RawInput {
                screen_rect: Some(screen),
                time: Some(time),
                events,
                ..Default::default()
            },
            |ctx| {
                let mut state = CoreUiState {
                    ui: &mut ui_state,
                    doc: &doc,
                    runtime: &runtime,
                    ctx,
                };
                let _ = block_on(region.draw(&mut state, root())).unwrap();
            },
        );
    }
    assert!(ui_state.state.viewport.start > notwig_core::TimeMus::zero());
}

#[test]
fn builder_arranger_pinch_zooms() {
    let region = BuilderArrangerRegion::default();
    let doc = doc_with_clip();
    let runtime = RuntimeView::default();
    let context = egui::Context::default();
    let mut ui_state = AppUiState::default();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    let pos = egui::pos2(300.0, 200.0);
    let old_ppb = ui_state.state.viewport.pixels_per_beat;
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![egui::Event::PointerMoved(pos), egui::Event::Zoom(2.0)],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = block_on(region.draw(&mut state, root())).unwrap();
        },
    );
    assert!(ui_state.state.viewport.pixels_per_beat > old_ppb);
}

#[test]
fn builder_arranger_pins_the_master_track_while_scrolling() {
    let region = BuilderArrangerRegion::default();
    let mut doc = doc();
    for offset in 0..12u128 {
        doc = apply(
            &doc,
            &Command::new(CommandPayload::CreateTrack {
                id: id::<Track>(2 + offset),
                chain_id: id::<DeviceChain>(102 + offset),
                kind: TrackKind::Audio,
                name: format!("Track {}", offset + 1),
                parent: None,
                index: None,
                color: None,
            }),
        )
        .unwrap()
        .doc;
    }
    let runtime = RuntimeView::default();
    let context = egui::Context::default();
    let mut ui_state = AppUiState::default();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    let pos = egui::pos2(300.0, 200.0);
    let _ = context.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![
                egui::Event::PointerMoved(pos),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, -120.0),
                    modifiers: egui::Modifiers::default(),
                },
            ],
            ..Default::default()
        },
        |ctx| {
            let mut state = CoreUiState {
                ui: &mut ui_state,
                doc: &doc,
                runtime: &runtime,
                ctx,
            };
            let _ = block_on(region.draw(&mut state, root())).unwrap();
        },
    );
    let mut state = CoreUiState {
        ui: &mut ui_state,
        doc: &doc,
        runtime: &runtime,
        ctx: &context,
    };
    let ui = block_on(region.draw(&mut state, root())).unwrap();
    let scene = ui.scene(vec2(400.0, 300.0));
    let master = find_placed_label(&scene.root, "Master").expect("pinned master");
    assert!(master.center().y > 200.0);
    assert!(find_placed_label(&scene.root, "Track 1").is_none());
}
